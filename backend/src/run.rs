//! Running a course exercise: assemble, link, run, and report each step.
//!
//! Every step runs inside bubblewrap (HW_APP_SANDBOX=1, the default): the
//! file system read-only but for the exercise's own folder, the home folder
//! and /tmp replaced by empty ones, no network, killed with the app. The
//! assembler is sandboxed too: `.incbin` and `.include` read any file it can
//! see, and the program could then print it.
//!
//! Limits per step: 5 s, 64 KiB of output per stream (a program printing
//! forever blocks on the full pipe and is killed at the timeout), and 256 MiB
//! of data memory (RLIMIT_DATA, which leaves qemu's address-space
//! reservations alone).

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::Serialize;
use tokio::io::AsyncReadExt;

use crate::settings;

pub const MAX_SOURCE: usize = 64 * 1024;
const MAX_OUTPUT: u64 = 64 * 1024;
const STEP_TIMEOUT: Duration = Duration::from_secs(5);
const DATA_LIMIT: u64 = 256 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    Intel,
    Arm,
}

impl Arch {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "intel" => Some(Self::Intel),
            "arm" => Some(Self::Arm),
            _ => None,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Intel => "INTEL",
            Self::Arm => "ARM",
        }
    }

    /// The program that runs this architecture's binaries here: the
    /// setting, else none when the machine is that architecture, else qemu.
    fn runner(self) -> Option<String> {
        if let Some(r) = settings::var(&format!("HW_APP_{}_RUNNER", self.key())) {
            return Some(r);
        }
        let native = match self {
            Self::Intel => cfg!(target_arch = "x86_64"),
            Self::Arm => cfg!(target_arch = "aarch64"),
        };
        (!native).then(|| match self {
            Self::Intel => "qemu-x86_64".to_string(),
            Self::Arm => "qemu-aarch64".to_string(),
        })
    }
}

/// One program the exercises need, and where it was found.
#[derive(Clone, Debug, Serialize)]
pub struct Tool {
    pub role: &'static str,
    pub name: String,
    pub path: Option<PathBuf>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Tools {
    pub tools: Vec<Tool>,
    /// bwrap's path; None when it is missing or the sandbox is switched off.
    pub sandbox: Option<PathBuf>,
    pub sandbox_required: bool,
    /// Why exercises cannot run here, or None when they can.
    pub missing: Option<String>,
}

pub fn tools(arch: Arch) -> Tools {
    let k = arch.key();
    let mut list = vec![
        tool("assembler", settings::var(&format!("HW_APP_{k}_AS"))),
        tool("linker", settings::var(&format!("HW_APP_{k}_LD"))),
    ];
    if let Some(r) = arch.runner() {
        list.push(tool("emulator", Some(r)));
    }
    let required = settings::var("HW_APP_SANDBOX").as_deref() != Some("0");
    let sandbox = if required { find("bwrap") } else { None };
    let mut missing: Vec<String> = list
        .iter()
        .filter(|t| t.path.is_none())
        .map(|t| format!("{} ({})", t.name, t.role))
        .collect();
    if required && sandbox.is_none() {
        missing.push("bwrap (sandbox; or set HW_APP_SANDBOX=0)".into());
    }
    Tools {
        tools: list,
        sandbox,
        sandbox_required: required,
        missing: (!missing.is_empty()).then(|| format!("not found: {}", missing.join(", "))),
    }
}

fn tool(role: &'static str, name: Option<String>) -> Tool {
    let name = name.unwrap_or_default();
    let path = find(&name);
    Tool { role, name, path }
}

/// A program by full path, or by name in HW_APP_TOOLS_PATH, then tools/bin
/// beside this binary, then PATH.
pub fn find(name: &str) -> Option<PathBuf> {
    if name.is_empty() {
        return None;
    }
    let p = Path::new(name);
    if p.is_absolute() {
        return p.is_file().then(|| p.to_path_buf());
    }
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Some(extra) = settings::var("HW_APP_TOOLS_PATH") {
        dirs.extend(std::env::split_paths(&extra));
    }
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|e| std::fs::canonicalize(&e).ok())
        .and_then(|e| e.parent().map(Path::to_path_buf))
    {
        dirs.push(exe_dir.join("tools").join("bin"));
    }
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    let exe = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    dirs.into_iter().map(|d| d.join(&exe)).find(|c| c.is_file())
}

/// What one step printed and how it ended.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Step {
    pub exit_code: Option<i32>,
    /// The signal that ended it (Unix), e.g. 11 for a segmentation fault.
    pub signal: Option<i32>,
    pub timed_out: bool,
    pub stdout: String,
    pub stderr: String,
    /// Output beyond 64 KiB was cut.
    pub truncated: bool,
}

impl Step {
    fn ok(&self) -> bool {
        self.exit_code == Some(0) && !self.timed_out
    }
}

/// The whole run. `stage` is the last step attempted: "assemble", "link"
/// or "run"; a step that failed stops the ones after it.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Outcome {
    pub stage: &'static str,
    pub assemble: Option<Step>,
    pub link: Option<Step>,
    pub run: Option<Step>,
}

/// Errors that are not the exercise's fault: tools missing, no temp folder.
#[derive(Debug)]
pub struct Unavailable(pub String);

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub async fn run(arch: Arch, source: &str) -> Result<Outcome, Unavailable> {
    let t = tools(arch);
    if let Some(m) = t.missing {
        return Err(Unavailable(m));
    }
    let path_of = |role: &str| {
        t.tools
            .iter()
            .find(|x| x.role == role)
            .and_then(|x| x.path.clone())
    };
    let (asm, ld) = (
        path_of("assembler").expect("checked"),
        path_of("linker").expect("checked"),
    );
    let emulator = path_of("emulator");

    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let work = std::env::temp_dir().join(format!("hw-run-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&work)
        .map_err(|e| Unavailable(format!("cannot make {}: {e}", work.display())))?;
    let _cleanup = RemoveOnDrop(work.clone());
    std::fs::write(work.join("prog.s"), source)
        .map_err(|e| Unavailable(format!("cannot write the source: {e}")))?;

    let sandbox = t.sandbox.as_deref();
    let mut out = Outcome {
        stage: "assemble",
        ..Default::default()
    };
    let s = step(sandbox, &work, &asm, &["prog.s", "-o", "prog.o"]).await?;
    let ok = s.ok();
    out.assemble = Some(s);
    if !ok {
        return Ok(out);
    }
    out.stage = "link";
    let s = step(sandbox, &work, &ld, &["prog.o", "-o", "prog"]).await?;
    let ok = s.ok();
    out.link = Some(s);
    if !ok {
        return Ok(out);
    }
    out.stage = "run";
    out.run = Some(match &emulator {
        Some(e) => step(sandbox, &work, e, &["./prog"]).await?,
        None => step(sandbox, &work, Path::new("./prog"), &[]).await?,
    });
    Ok(out)
}

struct RemoveOnDrop(PathBuf);
impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn step(
    sandbox: Option<&Path>,
    work: &Path,
    program: &Path,
    args: &[&str],
) -> Result<Step, Unavailable> {
    let mut cmd = match sandbox {
        Some(bwrap) => {
            let mut c = tokio::process::Command::new(bwrap);
            c.args(["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc"]);
            c.args(["--tmpfs", "/tmp"]);
            if let Some(home) = std::env::var_os("HOME") {
                c.arg("--tmpfs").arg(home);
            }
            c.arg("--bind").arg(work).arg(work);
            c.args(["--unshare-all", "--die-with-parent", "--new-session"]);
            c.args(["--clearenv", "--setenv", "PATH", "/usr/bin:/bin"]);
            c.arg("--chdir").arg(work).arg("--").arg(program).args(args);
            c
        }
        None => {
            let mut c = tokio::process::Command::new(program);
            c.args(args).current_dir(work).env_clear();
            c
        }
    };
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(unix)]
    limit_data(&mut cmd);

    let mut child = cmd
        .spawn()
        .map_err(|e| Unavailable(format!("cannot start {}: {e}", program.display())))?;
    let mut so = child.stdout.take().expect("piped").take(MAX_OUTPUT + 1);
    let mut se = child.stderr.take().expect("piped").take(MAX_OUTPUT + 1);
    // The buffers live outside the timed part, so a program killed at the
    // timeout still shows what it printed - often the clue to why it hung.
    let (mut a, mut b) = (Vec::new(), Vec::new());
    let status = {
        let collect = async {
            // A read error leaves what was read so far, which is all there is.
            let _ = tokio::join!(so.read_to_end(&mut a), se.read_to_end(&mut b));
            child.wait().await
        };
        tokio::time::timeout(STEP_TIMEOUT, collect).await
    };
    let mut s = Step {
        truncated: a.len() as u64 > MAX_OUTPUT || b.len() as u64 > MAX_OUTPUT,
        stdout: text(a),
        stderr: text(b),
        ..Default::default()
    };
    match status {
        Ok(Ok(st)) => {
            s.exit_code = st.code();
            #[cfg(unix)]
            {
                use std::os::unix::process::ExitStatusExt;
                s.signal = st.signal();
            }
        }
        Ok(Err(_)) => {}
        Err(_) => {
            s.timed_out = true;
            let _ = child.start_kill();
            let _ = child.wait().await;
        }
    }
    Ok(s)
}

fn text(mut b: Vec<u8>) -> String {
    b.truncate(MAX_OUTPUT as usize);
    String::from_utf8_lossy(&b).into_owned()
}

#[cfg(unix)]
fn limit_data(cmd: &mut tokio::process::Command) {
    // SAFETY: setrlimit is async-signal-safe, which is all pre_exec requires.
    unsafe {
        cmd.pre_exec(|| {
            let lim = libc::rlimit {
                rlim_cur: DATA_LIMIT,
                rlim_max: DATA_LIMIT,
            };
            if libc::setrlimit(libc::RLIMIT_DATA, &lim) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

//! Running a course exercise: assemble, link, run, and report each step.
//!
//! A program is built for one operating system ([`Os`]): a Linux program
//! makes system calls, a Windows program calls kernel32.dll. The API runs
//! the version for the OS this backend runs on; the tests also run the
//! Windows programs on Linux, under Wine.
//!
//! Linux: every step runs inside bubblewrap (HW_APP_SANDBOX=1, the
//! default): the file system read-only but for the exercise's own folder,
//! the home folder and /tmp replaced by empty ones, no network, killed with
//! the app. The assembler is sandboxed too: `.incbin` and `.include` read
//! any file it can see, and the program could then print it.
//!
//! Windows has no bubblewrap. Every step runs in a job object instead: the
//! time and memory limits below, no second process, and everything killed
//! when the step ends - but the program can read whatever the user can.
//! So on Windows exercises stay off until HW_APP_SANDBOX=0 says that is
//! accepted.
//!
//! Limits per step: 5 s (more for a program under Wine, whose first start
//! sets up a fresh prefix), 64 KiB of output per stream (a program printing
//! forever blocks on the full pipe and is killed at the timeout), and 256
//! MiB of memory (Linux: RLIMIT_DATA, which leaves qemu's address-space
//! reservations alone; Windows: the job's per-process limit).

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
/// Extra time for a run under Wine: setting up a new prefix takes seconds.
const WINE_EXTRA: Duration = Duration::from_secs(20);
#[cfg_attr(not(any(unix, windows)), allow(dead_code))]
const DATA_LIMIT: u64 = 256 * 1024 * 1024;

/// The kernel32.dll functions a Windows exercise may call. dlltool makes
/// the import library from this, so no MinGW C runtime is needed.
const KERNEL32_DEF: &str = "LIBRARY kernel32.dll\nEXPORTS\nExitProcess\nGetStdHandle\nWriteFile\nReadFile\nGetCommandLineA\nGetCommandLineW\nGetLastError\nSleep\nGetTickCount64\n";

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

    /// Whether this machine's processor runs the architecture directly.
    fn native(self) -> bool {
        match self {
            Self::Intel => cfg!(target_arch = "x86_64"),
            Self::Arm => cfg!(target_arch = "aarch64"),
        }
    }
}

/// The operating system a program is built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Os {
    Linux,
    Windows,
}

impl Os {
    /// The OS this backend runs on; anything but Windows counts as Linux,
    /// whose programs are the ones it can run there.
    pub fn host() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// How a built program is started here.
enum Runner {
    /// The processor and OS run it as it is.
    Native,
    /// Through another program: qemu or Wine.
    Program(String),
    /// It builds, but nothing here can run it; the reason.
    Cannot(String),
}

fn runner(os: Os, arch: Arch) -> Runner {
    let k = arch.key();
    let setting = match os {
        Os::Linux => format!("HW_APP_{k}_RUNNER"),
        Os::Windows => format!("HW_APP_WIN_{k}_RUNNER"),
    };
    if let Some(r) = settings::var(&setting) {
        return Runner::Program(r);
    }
    match (os, Os::host()) {
        (Os::Linux, _) if arch.native() => Runner::Native,
        (Os::Linux, _) => Runner::Program(match arch {
            Arch::Intel => "qemu-x86_64".into(),
            Arch::Arm => "qemu-aarch64".into(),
        }),
        // Windows on Arm runs x86-64 programs too, through its own emulator.
        (Os::Windows, Os::Windows) => match arch {
            Arch::Intel if cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) => {
                Runner::Native
            }
            Arch::Arm if arch.native() => Runner::Native,
            _ => Runner::Cannot(
                "an Arm Windows program runs only on an Arm Windows machine (Windows on Arm); an x86-64 Windows PC cannot run it".into(),
            ),
        },
        (Os::Windows, Os::Linux) => match arch {
            Arch::Intel if cfg!(target_arch = "x86_64") => Runner::Program("wine".into()),
            _ => Runner::Cannot(
                "Wine on this machine cannot run an Arm Windows program; it needs an Arm Windows machine".into(),
            ),
        },
    }
}

/// The name of a build tool: its setting, else the default for the OS the
/// program is for and the OS this backend runs on.
fn tool_name(os: Os, arch: Arch, role: &str) -> Option<String> {
    let k = arch.key();
    match os {
        Os::Linux => settings::var(&format!("HW_APP_{k}_{role}")),
        Os::Windows => settings::var(&format!("HW_APP_WIN_{k}_{role}")).or_else(|| {
            let tool = role.to_ascii_lowercase();
            Some(match (arch, Os::host()) {
                // MSYS2's UCRT64 and other MinGW-w64 toolchains on Windows.
                (Arch::Intel, Os::Windows) => tool,
                (Arch::Intel, Os::Linux) => format!("x86_64-w64-mingw32-{tool}"),
                (Arch::Arm, _) => format!("aarch64-w64-mingw32-{tool}"),
            })
        }),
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
    /// The OS the programs are built for: the backend's own for the API.
    pub os: Os,
    pub tools: Vec<Tool>,
    /// bwrap's path; None when it is missing, switched off, or on Windows.
    pub sandbox: Option<PathBuf>,
    pub sandbox_required: bool,
    /// What guards a run: "bubblewrap", "job object" or "none".
    pub isolation: &'static str,
    /// Why exercises cannot be built here, or None when they can.
    pub missing: Option<String>,
    /// Why a program that builds cannot be run here, or None when it can.
    pub not_run: Option<String>,
}

/// The tools for the backend's own OS.
pub fn tools(arch: Arch) -> Tools {
    tools_for(Os::host(), arch)
}

pub fn tools_for(os: Os, arch: Arch) -> Tools {
    let mut list = vec![
        tool("assembler", tool_name(os, arch, "AS")),
        tool("linker", tool_name(os, arch, "LD")),
    ];
    if os == Os::Windows {
        list.push(tool("import library maker", tool_name(os, arch, "DLLTOOL")));
    }
    let mut not_run = None;
    match runner(os, arch) {
        Runner::Native => {}
        Runner::Program(r) => list.push(tool("emulator", Some(r))),
        Runner::Cannot(why) => not_run = Some(why),
    }
    let required = settings::var("HW_APP_SANDBOX").as_deref() != Some("0");
    let on_windows = Os::host() == Os::Windows;
    let sandbox = if required && !on_windows {
        find("bwrap")
    } else {
        None
    };
    let mut missing: Vec<String> = list
        .iter()
        .filter(|t| t.path.is_none())
        .map(|t| format!("{} ({})", t.name, t.role))
        .collect();
    if required && on_windows {
        missing.push("a sandbox: bubblewrap exists only on Linux. Set HW_APP_SANDBOX=0 to run exercises in a job object, which limits time and memory but does not hide your files".into());
    } else if required && sandbox.is_none() {
        missing.push("bwrap (sandbox; or set HW_APP_SANDBOX=0)".into());
    }
    let isolation = if on_windows {
        "job object"
    } else if sandbox.is_some() {
        "bubblewrap"
    } else {
        "none"
    };
    Tools {
        os,
        tools: list,
        sandbox,
        sandbox_required: required,
        isolation,
        missing: (!missing.is_empty()).then(|| format!("not found: {}", missing.join(", "))),
        not_run,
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
    /// The OS the program was built for.
    pub os: Option<Os>,
    pub stage: &'static str,
    pub assemble: Option<Step>,
    pub link: Option<Step>,
    pub run: Option<Step>,
    /// Set when the program built but cannot be run here: why.
    pub not_run: Option<String>,
}

/// Errors that are not the exercise's fault: tools missing, no temp folder.
#[derive(Debug)]
pub struct Unavailable(pub String);

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Build and run a program for the backend's own OS.
pub async fn run(arch: Arch, source: &str) -> Result<Outcome, Unavailable> {
    run_for(Os::host(), arch, source).await
}

pub async fn run_for(os: Os, arch: Arch, source: &str) -> Result<Outcome, Unavailable> {
    let t = tools_for(os, arch);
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
    let wine = os == Os::Windows && emulator.is_some();

    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let work = std::env::temp_dir().join(format!("hw-run-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&work)
        .map_err(|e| Unavailable(format!("cannot make {}: {e}", work.display())))?;
    let _cleanup = RemoveOnDrop(work.clone());
    std::fs::write(work.join("prog.s"), source)
        .map_err(|e| Unavailable(format!("cannot write the source: {e}")))?;

    let sb = Sandbox {
        bwrap: t.sandbox.as_deref(),
        work: &work,
    };
    let mut out = Outcome {
        os: Some(os),
        stage: "assemble",
        ..Default::default()
    };
    let s = sb
        .step(&asm, &["prog.s", "-o", "prog.o"], &[], STEP_TIMEOUT)
        .await?;
    let ok = s.ok();
    out.assemble = Some(s);
    if !ok {
        return Ok(out);
    }
    out.stage = "link";
    let s = match os {
        Os::Linux => {
            sb.step(&ld, &["prog.o", "-o", "prog"], &[], STEP_TIMEOUT)
                .await?
        }
        Os::Windows => {
            std::fs::write(work.join("kernel32.def"), KERNEL32_DEF)
                .map_err(|e| Unavailable(format!("cannot write kernel32.def: {e}")))?;
            let machine = match arch {
                Arch::Intel => "i386:x86-64",
                Arch::Arm => "arm64",
            };
            let dlltool = path_of("import library maker").expect("checked");
            let lib = sb
                .step(
                    &dlltool,
                    &["-m", machine, "-d", "kernel32.def", "-l", "libkernel32.a"],
                    &[],
                    STEP_TIMEOUT,
                )
                .await?;
            if !lib.ok() {
                lib
            } else {
                sb.step(
                    &ld,
                    &[
                        "prog.o",
                        "libkernel32.a",
                        "-o",
                        "prog.exe",
                        "-e",
                        "_start",
                        "--subsystem",
                        "console",
                    ],
                    &[],
                    STEP_TIMEOUT,
                )
                .await?
            }
        }
    };
    let ok = s.ok();
    out.link = Some(s);
    if !ok {
        return Ok(out);
    }
    if let Some(why) = t.not_run {
        out.not_run = Some(why);
        return Ok(out);
    }
    out.stage = "run";
    let prog = match os {
        Os::Linux => "./prog",
        Os::Windows => "prog.exe",
    };
    let wine_env: Vec<(&str, String)> = if wine {
        vec![
            (
                "WINEPREFIX",
                work.join("wine").to_string_lossy().into_owned(),
            ),
            ("WINEDEBUG", "-all".into()),
            // No Mono or Gecko install dialog for a fresh prefix.
            ("WINEDLLOVERRIDES", "mscoree,mshtml=".into()),
        ]
    } else {
        Vec::new()
    };
    let timeout = if wine {
        STEP_TIMEOUT + WINE_EXTRA
    } else {
        STEP_TIMEOUT
    };
    out.run = Some(match &emulator {
        Some(e) => sb.step(e, &[prog], &wine_env, timeout).await?,
        None if os == Os::Windows => sb.step(&work.join(prog), &[], &wine_env, timeout).await?,
        None => sb.step(Path::new(prog), &[], &wine_env, timeout).await?,
    });
    Ok(out)
}

struct RemoveOnDrop(PathBuf);
impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Sandbox<'a> {
    bwrap: Option<&'a Path>,
    work: &'a Path,
}

impl Sandbox<'_> {
    async fn step(
        &self,
        program: &Path,
        args: &[&str],
        env: &[(&str, String)],
        timeout: Duration,
    ) -> Result<Step, Unavailable> {
        let work = self.work;
        let mut cmd = match self.bwrap {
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
                for (k, v) in env {
                    c.arg("--setenv").arg(k).arg(v);
                }
                c.arg("--chdir").arg(work).arg("--").arg(program).args(args);
                c
            }
            None => {
                let mut c = tokio::process::Command::new(program);
                c.args(args).current_dir(work).env_clear();
                // Windows programs and DLLs need these to start at all.
                #[cfg(windows)]
                for k in ["SystemRoot", "windir", "TEMP", "TMP"] {
                    if let Some(v) = std::env::var_os(k) {
                        c.env(k, v);
                    }
                }
                c.envs(env.iter().map(|(k, v)| (k, v)));
                c
            }
        };
        cmd.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        #[cfg(unix)]
        limit_data(&mut cmd);
        #[cfg(windows)]
        cmd.creation_flags(job::CREATE_SUSPENDED);

        let mut child = cmd
            .spawn()
            .map_err(|e| Unavailable(format!("cannot start {}: {e}", program.display())))?;
        // Into the job before it runs a single instruction; dropping the
        // job at the end of this step kills whatever is left in it.
        #[cfg(windows)]
        let _job = job::Job::enclose(&child)
            .map_err(|e| Unavailable(format!("cannot limit {}: {e}", program.display())))?;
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
            tokio::time::timeout(timeout, collect).await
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

/// The Windows guard: a job object per step. Started suspended, the process
/// is put in the job and only then resumed, so it never runs outside it.
#[cfg(windows)]
mod job {
    use std::io;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_ACTIVE_PROCESS, JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
    };
    use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

    pub use windows_sys::Win32::System::Threading::CREATE_SUSPENDED;

    pub struct Job(HANDLE);

    // The handle is only closed, never shared between threads at once.
    unsafe impl Send for Job {}

    impl Drop for Job {
        fn drop(&mut self) {
            // KILL_ON_JOB_CLOSE: closing the last handle ends every process
            // still in the job.
            unsafe { CloseHandle(self.0) };
        }
    }

    impl Job {
        pub fn enclose(child: &tokio::process::Child) -> io::Result<Job> {
            let process = child
                .raw_handle()
                .ok_or_else(|| io::Error::other("the process has already ended"))?
                as HANDLE;
            let pid = child
                .id()
                .ok_or_else(|| io::Error::other("the process has already ended"))?;
            // SAFETY: plain Win32 calls on handles this function owns or
            // borrows for its duration; the struct is zeroed, then filled.
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if job.is_null() {
                    return Err(io::Error::last_os_error());
                }
                let job = Job(job);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
                    | JOB_OBJECT_LIMIT_PROCESS_MEMORY
                    | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
                    // A crash ends the program instead of opening a
                    // Windows Error Reporting dialog that waits forever.
                    | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
                info.BasicLimitInformation.ActiveProcessLimit = 1;
                info.ProcessMemoryLimit = super::DATA_LIMIT as usize;
                if SetInformationJobObject(
                    job.0,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const _,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                ) == 0
                {
                    return Err(io::Error::last_os_error());
                }
                if AssignProcessToJobObject(job.0, process) == 0 {
                    return Err(io::Error::last_os_error());
                }
                resume(pid)?;
                Ok(job)
            }
        }
    }

    /// Resume the threads of a process started with CREATE_SUSPENDED: its
    /// one main thread. tokio does not hand out the thread handle, so it is
    /// found by process id.
    unsafe fn resume(pid: u32) -> io::Result<()> {
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
            if snap == INVALID_HANDLE_VALUE {
                return Err(io::Error::last_os_error());
            }
            let mut entry: THREADENTRY32 = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
            let mut resumed = 0;
            let mut more = Thread32First(snap, &mut entry) != 0;
            while more {
                if entry.th32OwnerProcessID == pid {
                    let thread = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                    if !thread.is_null() {
                        if ResumeThread(thread) != u32::MAX {
                            resumed += 1;
                        }
                        CloseHandle(thread);
                    }
                }
                more = Thread32Next(snap, &mut entry) != 0;
            }
            CloseHandle(snap);
            if resumed == 0 {
                return Err(io::Error::other("could not resume the program's thread"));
            }
            Ok(())
        }
    }
}

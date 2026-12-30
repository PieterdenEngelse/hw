//! Every course file goes through the app's own runner (sandbox, limits
//! and all): an example or solution must produce what its header says
//! (`/* expect-exit: N */`, `/* expect-out: text */` with \n escapes), and
//! an exercise starter must at least assemble and link, so a learner never
//! starts from a broken file.
//!
//! The Windows versions (files/<course>/windows/) go through the same
//! runner for Windows: built with the MinGW-w64 binutils; the x86-64 ones
//! run under Wine, the Arm ones are only built - nothing on an x86-64 Linux
//! machine runs an Arm Windows program.
//!
//! Needs the exercise tools: the dev shell sets HW_APP_TOOLS_PATH to them
//! and has the Windows tools on PATH.

use std::path::PathBuf;

use hw_backend::run::{self, Arch, Os};

fn files(course: &str, os: Os) -> Vec<PathBuf> {
    let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../frontend/fro/src/course/files")
        .join(course);
    if os == Os::Windows {
        dir = dir.join("windows");
    }
    let mut v: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "s"))
        .collect();
    v.sort();
    assert!(!v.is_empty(), "no course files in {}", dir.display());
    v
}

fn header(src: &str, key: &str) -> Option<String> {
    let start = src.find(&format!("/* {key}: "))? + key.len() + 5;
    let end = src[start..].find(" */")? + start;
    Some(src[start..end].replace("\\n", "\n"))
}

async fn check(course: &str, os: Os, arch: Arch) {
    if let Some(m) = run::tools_for(os, arch).missing {
        panic!("{course} ({os:?}): exercise tools {m} - run inside `nix develop`");
    }
    let mut failures = Vec::new();
    for path in files(course, os) {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let src = std::fs::read_to_string(&path).unwrap();
        let out = run::run_for(os, arch, &src)
            .await
            .expect("tools checked above");
        let starter = name.contains(".ex.");
        let built = out.link.as_ref().is_some_and(|s| s.exit_code == Some(0));
        if !built {
            let err = out
                .link
                .or(out.assemble)
                .map(|s| s.stderr)
                .unwrap_or_default();
            failures.push(format!("{name}: does not build: {err}"));
            continue;
        }
        if starter {
            continue;
        }
        assert!(
            header(&src, "expect-exit").is_some() || header(&src, "expect-out").is_some(),
            "{name}: no expect-exit or expect-out header"
        );
        if out.not_run.is_some() {
            // Built is all this machine can check (Arm Windows programs).
            continue;
        }
        let r = out.run.expect("built, so it ran");
        let want_exit = header(&src, "expect-exit").map(|v| v.parse::<i32>().unwrap());
        let want_out = header(&src, "expect-out");
        assert!(
            want_exit.is_some() || want_out.is_some(),
            "{name}: no expect-exit or expect-out header"
        );
        if want_exit.is_some() && r.exit_code != want_exit {
            failures.push(format!(
                "{name}: exit {:?}, want {want_exit:?}",
                r.exit_code
            ));
        }
        if let Some(w) = want_out {
            if r.stdout != w {
                failures.push(format!("{name}: printed {:?}, want {w:?}", r.stdout));
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[tokio::test]
async fn intel_course_files() {
    check("intel", Os::Linux, Arch::Intel).await;
}

#[tokio::test]
async fn arm_course_files() {
    check("arm", Os::Linux, Arch::Arm).await;
}

#[tokio::test]
async fn intel_course_files_windows() {
    check("intel", Os::Windows, Arch::Intel).await;
}

#[tokio::test]
async fn arm_course_files_windows() {
    check("arm", Os::Windows, Arch::Arm).await;
}

/// Every lesson has its Windows version: the same file names in windows/.
#[test]
fn every_program_has_a_windows_version() {
    for course in ["intel", "arm"] {
        let names = |os| -> Vec<String> {
            files(course, os)
                .iter()
                .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
                .collect()
        };
        assert_eq!(names(Os::Linux), names(Os::Windows), "{course}");
    }
}

/// A program that never ends is stopped at the timeout, and one that
/// prints forever is cut, not collected into memory.
#[tokio::test]
async fn runaway_programs_are_stopped() {
    let forever =
        "    .intel_syntax noprefix\n    .text\n    .globl _start\n_start:\n    jmp _start\n";
    let r = run::run(Arch::Intel, forever).await.unwrap().run.unwrap();
    assert!(r.timed_out);

    let spam = "    .intel_syntax noprefix\n    .data\nm: .ascii \"yyyyyyyyyyyyyyyy\"\n    .text\n    .globl _start\n_start:\n    mov rax, 1\n    mov rdi, 1\n    lea rsi, [rip + m]\n    mov rdx, 16\n    syscall\n    jmp _start\n";
    let r = run::run(Arch::Intel, spam).await.unwrap().run.unwrap();
    assert!(r.truncated && r.stdout.len() <= 64 * 1024);
}

/// The sandbox hides the home folder: a program cannot read its files.
#[tokio::test]
async fn sandbox_hides_home() {
    let home = std::env::var("HOME").unwrap();
    // .incbin would pull the file into the binary at assembly time.
    let src = format!(
        "    .intel_syntax noprefix\n    .data\n    .incbin \"{home}/.bashrc\"\n    .text\n    .globl _start\n_start:\n    mov rax, 60\n    mov rdi, 0\n    syscall\n"
    );
    let out = run::run(Arch::Intel, &src).await.unwrap();
    if run::tools(Arch::Intel).sandbox.is_some() {
        let a = out.assemble.unwrap();
        assert_ne!(a.exit_code, Some(0), "assembler read a file in $HOME");
    }
}

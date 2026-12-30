//! Every setting this app reads, in one registry.
//!
//! Same rule as ldap and glpi-inv: nothing reads an `HW_APP_*` variable with
//! `env::var` directly - it goes through [`var`], so this table is the
//! complete list and an env template can be generated from it. A test
//! enforces that.

/// One environment setting.
pub struct Setting {
    pub name: &'static str,
    pub default: Option<&'static str>,
    pub help: &'static str,
}

pub const SETTINGS: &[Setting] = &[
    Setting {
        name: "HW_APP_LISTEN",
        default: Some("127.0.0.1:3400"),
        help: "Address the backend listens on. Loopback by default.",
    },
    Setting {
        name: "HW_APP_STATIC_DIR",
        default: None,
        help: "Directory holding the built web bundle (index.html). Unset: web/ beside the program; without one there, API only.",
    },
    Setting {
        name: "HW_APP_TOOLS_PATH",
        default: None,
        help: "More folders where exercises look for the assembler, linker and emulator, before PATH; separated like PATH. Unset: tools/bin beside the program (where just install-tools puts them), then PATH.",
    },
    Setting {
        name: "HW_APP_INTEL_AS",
        default: Some("as"),
        help: "Assembler for the x86-64 course: GNU as for x86-64. A name looked up as above, or a full path.",
    },
    Setting {
        name: "HW_APP_INTEL_LD",
        default: Some("ld"),
        help: "Linker for the x86-64 course: GNU ld for x86-64.",
    },
    Setting {
        name: "HW_APP_INTEL_RUNNER",
        default: None,
        help: "Program that runs an x86-64 binary, e.g. qemu-x86_64. Unset: none on an x86-64 machine (it runs natively), qemu-x86_64 on any other.",
    },
    Setting {
        name: "HW_APP_ARM_AS",
        default: Some("aarch64-unknown-linux-gnu-as"),
        help: "Assembler for the Arm (AArch64) course: GNU as targeting aarch64. Debian and Ubuntu name it aarch64-linux-gnu-as.",
    },
    Setting {
        name: "HW_APP_ARM_LD",
        default: Some("aarch64-unknown-linux-gnu-ld"),
        help: "Linker for the Arm (AArch64) course. Debian and Ubuntu name it aarch64-linux-gnu-ld.",
    },
    Setting {
        name: "HW_APP_ARM_RUNNER",
        default: None,
        help: "Program that runs an AArch64 binary. Unset: qemu-aarch64 on an x86-64 machine, none on an AArch64 one (it runs natively).",
    },
    Setting {
        name: "HW_APP_WIN_INTEL_AS",
        default: None,
        help: "Assembler for the x86-64 course's Windows programs: GNU as making Windows object files. Unset: as on Windows (MSYS2 UCRT64 or another MinGW-w64 toolchain), x86_64-w64-mingw32-as elsewhere.",
    },
    Setting {
        name: "HW_APP_WIN_INTEL_LD",
        default: None,
        help: "Linker for the x86-64 course's Windows programs. Unset: ld on Windows, x86_64-w64-mingw32-ld elsewhere.",
    },
    Setting {
        name: "HW_APP_WIN_INTEL_DLLTOOL",
        default: None,
        help: "dlltool for the x86-64 course's Windows programs: makes the kernel32.dll import library. Unset: dlltool on Windows, x86_64-w64-mingw32-dlltool elsewhere.",
    },
    Setting {
        name: "HW_APP_WIN_INTEL_RUNNER",
        default: None,
        help: "Program that runs an x86-64 Windows program. Unset: none on Windows (it runs natively, also on Windows on Arm), wine on an x86-64 Linux machine.",
    },
    Setting {
        name: "HW_APP_WIN_ARM_AS",
        default: None,
        help: "Assembler for the Arm course's Windows programs (Windows on Arm). Unset: aarch64-w64-mingw32-as.",
    },
    Setting {
        name: "HW_APP_WIN_ARM_LD",
        default: None,
        help: "Linker for the Arm course's Windows programs. Unset: aarch64-w64-mingw32-ld.",
    },
    Setting {
        name: "HW_APP_WIN_ARM_DLLTOOL",
        default: None,
        help: "dlltool for the Arm course's Windows programs. Unset: aarch64-w64-mingw32-dlltool.",
    },
    Setting {
        name: "HW_APP_WIN_ARM_RUNNER",
        default: None,
        help: "Program that runs an Arm Windows program. Unset: none on an Arm Windows machine (it runs natively); anywhere else such a program is built but not run.",
    },
    Setting {
        name: "HW_APP_SANDBOX",
        default: Some("1"),
        help: "1: run exercises inside bubblewrap (bwrap): no network, home folder hidden, file system read-only. Without bwrap an exercise is refused - and on Windows, which has no bubblewrap, always. 0: run them without it; on Windows every step then runs in a job object (time and memory limits, no second process), which does not hide your files.",
    },
];

/// The value of a registered setting: the environment, else its default.
///
/// Panics on an unregistered name - that is a programming error, and the
/// point of the registry is that it cannot happen quietly.
pub fn var(name: &str) -> Option<String> {
    let s = SETTINGS
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("setting {name} is not registered in settings.rs"));
    match std::env::var(name) {
        Ok(v) if !v.is_empty() => Some(v),
        _ => s.default.map(str::to_string),
    }
}

/// An env file listing every setting, commented with its help text.
pub fn env_template() -> String {
    let mut out = String::new();
    for s in SETTINGS {
        out.push_str(&format!("# {}\n", s.help));
        match s.default {
            Some(d) => out.push_str(&format!("#{}={d}\n\n", s.name)),
            None => out.push_str(&format!("{}=\n\n", s.name)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No source file reads an HW_APP_ variable behind the registry's back.
    #[test]
    fn no_stray_env_reads() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
        let needle = ["env::var(\"", "HW_APP"].concat();
        let mut stack = vec![std::path::PathBuf::from(dir)];
        while let Some(p) = stack.pop() {
            for e in std::fs::read_dir(&p).unwrap() {
                let path = e.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|x| x == "rs") {
                    let text = std::fs::read_to_string(&path).unwrap();
                    assert!(
                        !text.contains(&needle),
                        "{} reads an HW_APP_ variable directly; use settings::var",
                        path.display()
                    );
                }
            }
        }
    }

    #[test]
    fn names_are_unique() {
        for (i, a) in SETTINGS.iter().enumerate() {
            assert!(
                SETTINGS[i + 1..].iter().all(|b| b.name != a.name),
                "{} registered twice",
                a.name
            );
        }
    }
}

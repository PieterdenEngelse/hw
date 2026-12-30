//! The Linux and Windows pages, linked from the two tiles on top of Assem:
//! assembly on each system in general - how a program asks the system for
//! things, the tools, exit codes - with the courses as one case.
//! Each section's heading links to its own page (TOPICS, SystemTopicPage).
//! Section bodies use RichText (`backticks`, `[[term]]`); tables are markup.
use crate::app::Route;
use crate::components::{BinutilsTable, RichText};
use crate::pages::distros::slug;
use crate::pages::distros::{
    DistroGrid, TileLink, LINUX_DISTROS, WINDOWS_ASSEMBLERS, WINDOWS_VERSIONS, WSL_DISTROS,
};
use crate::pages::variants::VariantGrid;
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

/// One tile's summary on the Assem page and its info text.
#[derive(PartialEq)]
pub struct System {
    pub title: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
}

pub static LINUX: System = System {
    title: "Linux",
    summary: "Assembly on Linux: how a program asks the kernel for things, the tools per distribution, and exit codes.",
    info: "How assembly programs work on Linux, on any distribution: they ask the kernel for everything through system calls, they are built with GNU as and ld (the packages on NixOS, Debian, Ubuntu, Fedora, RHEL, Arch and openSUSE), and they end with an exit code from 0 to 255. The courses on this page are Linux programs.",
};

pub static WINDOWS: System = System {
    title: "Windows",
    summary: "Assembly on Windows: how a program asks Windows for things, its tools and exit codes, and Linux programs in WSL.",
    info: "How assembly programs work on Windows: they call functions in Windows' system libraries instead of making system calls, they are built with Windows tools, and their exit codes are 32 bits. Linux programs - the courses on this page among them - run on Windows inside WSL.",
};

const LINUX_INTRO: &str = "Everything outside the processor - printing text, reading a file, ending - is a system call: a request to the Linux kernel. The program puts the request's number and arguments in registers and runs one instruction (`syscall` on x86-64, `svc #0` on Arm). The numbers differ per processor but never change, so a program needs no library at all.\n\nThat makes a Linux program independent of the distribution: the same file runs on all of them, on a processor of its own kind, or under [[qemu]] on another. The courses here are such programs.";

const LINUX_INSTALL: &str = "GNU [[as]] and [[ld]] build a program, from the [[binutils]] package, which every distribution has. The ordinary package builds programs for the computer's own processor: on a PC, x86-64 programs - and 32-bit x86 ones too, with `as --32` and `ld -m elf_i386`, which a 64-bit PC runs directly.\n\nFor any other processor family there is a [[cross-binutils|cross binutils]], one per target, its programs named after it (`riscv64-linux-gnu-as`). What it builds does not run on the PC; [[qemu]]'s user-mode emulator runs it, one program per family ([[qemu|qemu-riscv64]]), all in one package. The first table lists all nine families; on an Arm computer the roles swap, and AArch64 is the native one.\n\nPackage names differ per distribution: Debian and Ubuntu call a cross binutils `binutils-` and the target, Fedora mostly the same, Arch the target and `-binutils`, openSUSE `cross-` and the processor and `-binutils`, NixOS has them under `pkgsCross`. Not every distribution packages every target. The second table gives the exact packages on each distribution for x86-64 and AArch64, the two families the courses here use; the app's Run button also needs [[bubblewrap]] (`bwrap`), and under each course the Assem page says whether everything was found.";

const LINUX_EXIT: &str = "A program ends by handing Linux a number, its exit code. Only the lowest 8 bits reach the program that started it, so 0-255 survive: exit with 300 and the parent sees 44. 0 means success, anything else some kind of failure.\n\nThe number means the same on every processor Linux runs on; only the request differs, family by family (the table). The newer families - AArch64, RISC-V, LoongArch - share one numbering of system calls, so exit is 93 on all three; the older ones kept their own: 1 on 32-bit x86, 32-bit Arm, PowerPC and s390x, 60 on x86-64, 4001 on MIPS (whose numbers start at 4000). A program killed by a [[signal]] has no exit code: a shell then shows 128 + the signal number, such as 139 for a [[segfault|segmentation fault]] (signal 11). The Run button in the courses names the signal instead.";

const WINDOWS_WHY: &str = "A Linux program asks the Linux kernel for everything through system calls. Windows does not understand those requests, so a Linux program cannot run on Windows itself - the courses here neither. It runs in WSL (Windows Subsystem for Linux), which runs a real Linux kernel beside Windows.";

const WINDOWS_WSL: &str = "`wsl --install`, in a PowerShell opened as administrator, installs WSL with Ubuntu; restart when it asks. From then on the Ubuntu window is a Linux like any other, and the tools install as on Ubuntu (the Tools page under Linux). `sudo apt install binutils` gives [[as]] and [[ld]] for x86-64 programs, the PC's own processor. For another processor family add its [[cross-binutils|cross binutils]] - `binutils-aarch64-linux-gnu`, `binutils-riscv64-linux-gnu` and so on, one per family - and `qemu-user`, whose [[qemu]] programs run what they build.\n\nThis app is one such case: its two courses need `sudo apt install binutils binutils-aarch64-linux-gnu qemu-user bubblewrap` - [[binutils]] for x86-64, the cross binutils and [[qemu]] for AArch64, and [[bubblewrap]] for the sandbox every Run step is in. It then runs in WSL as on any Linux, and a browser on Windows reaches it at `localhost`.";

const WINDOWS_OWN: &str = "A Windows program does not make system calls itself: Windows changes their numbers between versions. It calls functions in Windows' system libraries instead (`kernel32.dll` and others), by the same rules as any function call - to end, `ExitProcess`, with the exit code in `ecx` on x86-64.\n\nThe tools: Microsoft's own assembler, MASM (`ml64`), with its linker `link`, both from Visual Studio; GNU `as` and `ld` from MSYS2 or MinGW; or NASM. Each makes a Windows program (an `.exe`), not a Linux one.";

const WINDOWS_EXIT: &str = "A Windows exit code is 32 bits, so 300 stays 300. 0 to 255 report the same as on Linux, and 0 means success there too.\n\nA crash is not 128 + a signal: the program ends with an error code such as 3221225477 (hex `C0000005`, an access violation), which `cmd` shows as -1073741819. In WSL a program is a Linux program and follows the Linux rules.";

const TH: &str = "text-sm";
const TD: &str = "font-mono text-xs";

#[component]
pub fn LinuxPage() -> Element {
    rsx! {
        SystemPage {
            title: LINUX.title,
            before: rsx! {
                VariantGrid {}
            },
            after: rsx! {
                DistroGrid {
                    heading: "Distributions",
                    intro: "The same programs run on every distribution; what differs is how to install the tools. The info button on each tile says what the distribution is.",
                    items: &LINUX_DISTROS,
                    link: TileLink::LinuxDistro,
                }
            },
            SystemTopics { system: Sys::Linux }
        }
    }
}

#[component]
pub fn WindowsPage() -> Element {
    rsx! {
        SystemPage {
            title: WINDOWS.title,
            before: rsx! {
                DistroGrid {
                    heading: "Assemblers for Windows",
                    intro: "Each makes Windows programs (`.exe`). They differ in syntax, in how they are installed, and in whether a separate linker writes the program.",
                    items: &WINDOWS_ASSEMBLERS,
                    link: TileLink::WindowsAssembler,
                }
            },
            after: rsx! {
                DistroGrid {
                    heading: "Windows versions",
                    intro: "What each version offers for assembly: WSL for Linux programs, and its own tools for Windows programs.",
                    items: &WINDOWS_VERSIONS,
                    link: TileLink::WindowsVersion,
                }
                DistroGrid {
                    heading: "Distributions in WSL",
                    intro: "WSL runs a Linux distribution of your choice: `wsl --install -d` and its name, as on each tile. `wsl --list --online` lists all of them, also Oracle Linux, SUSE Linux Enterprise, Azure Linux and eLxr. Inside, the tools install as on that distribution's own Linux tile.",
                    items: &WSL_DISTROS,
                    link: TileLink::WslDistro,
                }
            },
            SystemTopics { system: Sys::Windows }
        }
    }
}

/// Breadcrumb, heading, and the parts flowing in newspaper columns, as on a
/// lesson page; `before` goes above them (the Windows assemblers), `after`
/// below them (the distribution tiles).
#[component]
fn SystemPage(
    title: &'static str,
    #[props(default)] before: Option<Element>,
    after: Element,
    children: Element,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / {title}"
            }
            h1 { class: "text-2xl font-semibold", "{title}" }
            if let Some(b) = before {
                {b}
            }
            div { class: "gap-8 md:columns-2 xl:columns-3", {children} }
            {after}
        }
    }
}

/// Which system page a topic belongs to.
#[derive(Clone, Copy, PartialEq)]
pub enum Sys {
    Linux,
    Windows,
}

/// A section of the Linux or Windows page: the overview shows its heading,
/// linked to its own page (/assem/linux/about/:topic,
/// /assem/windows/about/:topic), and its summary; the page holds the content.
pub struct SysTopic {
    pub system: Sys,
    pub slug: &'static str,
    pub heading: &'static str,
    pub summary: &'static str,
}

pub static TOPICS: [SysTopic; 7] = [
    SysTopic {
        system: Sys::Linux,
        slug: "system-calls",
        heading: "System calls",
        summary: "How a program asks the Linux kernel for everything, and why that makes it run on every distribution.",
    },
    SysTopic {
        system: Sys::Linux,
        slug: "tools",
        heading: "Tools, per distribution",
        summary: "What builds and runs a program for any processor family - [[binutils]], the [[cross-binutils|cross versions]], [[qemu]], [[bubblewrap]] - and the packages per distribution.",
    },
    SysTopic {
        system: Sys::Linux,
        slug: "exit-codes",
        heading: "Exit codes",
        summary: "The number a program ends with: 0-255, and 128 + the signal when it was killed.",
    },
    SysTopic {
        system: Sys::Windows,
        slug: "windows-programs",
        heading: "Windows programs",
        summary: "How a Windows program asks Windows for things - through its system libraries - and the tools that build one.",
    },
    SysTopic {
        system: Sys::Windows,
        slug: "linux-programs",
        heading: "Linux programs on Windows",
        summary: "Why a Linux program, the courses here among them, cannot run on Windows itself but runs in WSL.",
    },
    SysTopic {
        system: Sys::Windows,
        slug: "wsl",
        heading: "Setting up WSL",
        summary: "Installing WSL with Ubuntu, then the tools, so this app runs there as on any Linux.",
    },
    SysTopic {
        system: Sys::Windows,
        slug: "exit-codes",
        heading: "Exit codes on Windows",
        summary: "32-bit exit codes, and error codes instead of signals when a program crashes.",
    },
];

impl Sys {
    fn title(self) -> &'static str {
        match self {
            Sys::Linux => LINUX.title,
            Sys::Windows => WINDOWS.title,
        }
    }
    fn page(self) -> Route {
        match self {
            Sys::Linux => Route::LinuxPage {},
            Sys::Windows => Route::WindowsPage {},
        }
    }
    fn topic_route(self, topic: &str) -> Route {
        let topic = topic.to_string();
        match self {
            Sys::Linux => Route::LinuxTopicPage { topic },
            Sys::Windows => Route::WindowsTopicPage { topic },
        }
    }
}

/// The overview's sections: linked heading and summary each.
#[component]
fn SystemTopics(system: Sys) -> Element {
    rsx! {
        for t in TOPICS.iter().filter(|t| t.system == system) {
            section { key: "{t.slug}", class: "mb-4 break-inside-avoid",
                h2 { class: "mb-1 text-lg font-semibold",
                    Link {
                        class: "link link-primary link-hover",
                        to: system.topic_route(t.slug),
                        "{t.heading}"
                    }
                }
                RichText { class: "text-base-content/70", text: t.summary }
            }
        }
    }
}

#[component]
pub fn LinuxTopicPage(topic: String) -> Element {
    rsx! { SystemTopicPage { system: Sys::Linux, topic } }
}

#[component]
pub fn WindowsTopicPage(topic: String) -> Element {
    rsx! { SystemTopicPage { system: Sys::Windows, topic } }
}

/// One topic on its own page: breadcrumb, heading, summary, the text in
/// newspaper columns and any table below it at full width.
#[component]
fn SystemTopicPage(system: Sys, topic: String) -> Element {
    let Some(t) = TOPICS
        .iter()
        .find(|t| t.system == system && t.slug == topic)
    else {
        let sys = system.title().to_lowercase();
        return rsx! { PageNotFound { segments: vec!["assem".into(), sys, "about".into(), topic] } };
    };
    let (text, table) = match (system, t.slug) {
        (Sys::Linux, "system-calls") => (LINUX_INTRO, None),
        (Sys::Linux, "tools") => (
            LINUX_INSTALL,
            Some(rsx! {
                FamilyToolsTable {}
                BinutilsTable {}
            }),
        ),
        (Sys::Linux, _) => (LINUX_EXIT, Some(rsx! { LinuxExitTable {} })),
        (Sys::Windows, "windows-programs") => (WINDOWS_OWN, None),
        (Sys::Windows, "linux-programs") => (WINDOWS_WHY, None),
        (Sys::Windows, "wsl") => (WINDOWS_WSL, None),
        (Sys::Windows, _) => (WINDOWS_EXIT, Some(rsx! { WindowsExitTable {} })),
    };
    let title = system.title();
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / "
                Link { class: "link link-primary link-hover", to: system.page(), "{title}" }
                " / {t.heading}"
            }
            h1 { class: "text-2xl font-semibold", "{t.heading}" }
            RichText { class: "text-base-content/70", text: t.summary }
            div { class: "gap-8 md:columns-2 xl:columns-3", RichText { text } }
            if let Some(table) = table {
                {table}
            }
        }
    }
}

/// The tools per family on a PC: (family, assembler and linker, Debian and
/// Ubuntu package, the qemu program that runs it). From the Tools lines in
/// variants.rs, whose programs were built with them; Debian's LoongArch
/// package was not checked, so its cell says so.
const FAMILY_TOOLS: [(&str, &str, &str, &str); 9] = [
    ("x86-64", "as, ld", "binutils", "runs directly"),
    (
        "x86 (32-bit)",
        "as --32, ld -m elf_i386",
        "binutils",
        "runs directly",
    ),
    (
        "AArch64",
        "aarch64-linux-gnu-as, -ld",
        "binutils-aarch64-linux-gnu",
        "[[qemu|qemu-aarch64]]",
    ),
    (
        "Arm 32-bit",
        "arm-linux-gnueabihf-as, -ld",
        "binutils-arm-linux-gnueabihf",
        "[[qemu|qemu-arm]]",
    ),
    (
        "RISC-V",
        "riscv64-linux-gnu-as, -ld",
        "binutils-riscv64-linux-gnu",
        "[[qemu|qemu-riscv64]]",
    ),
    (
        "PowerPC / POWER",
        "powerpc64le-linux-gnu-as, -ld",
        "binutils-powerpc64le-linux-gnu",
        "[[qemu|qemu-ppc64le]]",
    ),
    (
        "s390x (IBM Z)",
        "s390x-linux-gnu-as, -ld",
        "binutils-s390x-linux-gnu",
        "[[qemu|qemu-s390x]]",
    ),
    (
        "MIPS",
        "mips-linux-gnu-as, -ld",
        "binutils-mips-linux-gnu",
        "[[qemu|qemu-mips]]",
    ),
    (
        "LoongArch",
        "loongarch64-linux-gnu-as, -ld",
        "not checked",
        "[[qemu|qemu-loongarch64]]",
    ),
];

/// The tools for every family on a PC; each family's name opens its page.
#[component]
fn FamilyToolsTable() -> Element {
    rsx! {
        div { class: "mb-4 overflow-x-auto",
            table { class: "table table-sm",
                thead {
                    tr {
                        th { class: TH, "Processor family" }
                        th { class: TH, "Assembler, linker" }
                        th { class: TH, "Debian, Ubuntu package" }
                        th { class: TH, "Runs on a PC with" }
                    }
                }
                tbody {
                    for (family , tools , package , run) in FAMILY_TOOLS {
                        tr { key: "{family}",
                            td { class: TH,
                                Link {
                                    class: "link link-primary link-hover",
                                    to: Route::LinuxEntryPage {
                                        entry: slug(family),
                                    },
                                    "{family}"
                                }
                            }
                            td { class: TD, "{tools}" }
                            td { class: TD, "{package}" }
                            td {
                                RichText { class: "font-mono", text: run }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The exit request on every family Linux runs on: (family, number and
/// where it goes, where the exit code goes, the instruction). From the exit
/// programs in variants.rs, each assembled and run under qemu-user.
const EXIT_REQUESTS: [(&str, &str, &str, &str); 9] = [
    ("x86-64", "60, in [[rax]]", "[[rdi]]", "syscall"),
    (
        "x86 (32-bit)",
        "1, in [[i386-gp|eax]]",
        "[[i386-gp|ebx]]",
        "int 0x80",
    ),
    ("AArch64", "93, in [[x8]]", "[[x0]]", "svc #0"),
    (
        "Arm 32-bit",
        "1, in [[arm32-r|r7]]",
        "[[arm32-r|r0]]",
        "svc #0",
    ),
    ("RISC-V", "93, in [[rv-x|a7]]", "[[rv-x|a0]]", "ecall"),
    (
        "PowerPC / POWER",
        "1, in [[ppc-r|r0]]",
        "[[ppc-r|r3]]",
        "sc",
    ),
    (
        "s390x (IBM Z)",
        "1, in the instruction",
        "[[s390-r|%r2]]",
        "svc 1",
    ),
    (
        "MIPS",
        "4001, in [[mips-r|$v0]]",
        "[[mips-r|$a0]]",
        "syscall",
    ),
    (
        "LoongArch",
        "93, in [[la-r|$a7]]",
        "[[la-r|$a0]]",
        "syscall 0",
    ),
];

/// The exit request per family; each family's name opens its page.
#[component]
fn LinuxExitTable() -> Element {
    rsx! {
        div { class: "overflow-x-auto",
            table { class: "table table-sm",
                thead {
                    tr {
                        th { class: TH, "Processor family" }
                        th { class: TH, "Exit request number" }
                        th { class: TH, "The exit code goes in" }
                        th { class: TH, "The instruction that asks Linux" }
                    }
                }
                tbody {
                    for (family , number , code , ins) in EXIT_REQUESTS {
                        tr { key: "{family}",
                            td { class: TH,
                                Link {
                                    class: "link link-primary link-hover",
                                    to: Route::LinuxEntryPage {
                                        entry: slug(family),
                                    },
                                    "{family}"
                                }
                            }
                            td {
                                RichText { class: "font-mono", text: number }
                            }
                            td {
                                RichText { class: "font-mono", text: code }
                            }
                            td { class: TD, "{ins}" }
                        }
                    }
                }
            }
        }
    }
}

/// Exit codes on Linux beside Windows.
#[component]
fn WindowsExitTable() -> Element {
    rsx! {
        div { class: "overflow-x-auto",
            table { class: "table table-sm",
                thead {
                    tr {
                        th { class: TH, "" }
                        th { class: TH, "Linux" }
                        th { class: TH, "Windows" }
                    }
                }
                tbody {
                    tr {
                        td { class: TH, "Codes that survive" }
                        td { class: TH, "0-255 (300 shows as 44)" }
                        td { class: TH, "32 bits (300 stays 300)" }
                    }
                    tr {
                        td { class: TH, "A crash shows as" }
                        td { class: TH, "128 + signal, e.g. 139" }
                        td { class: TH, "an error code, e.g. C0000005" }
                    }
                    tr {
                        td { class: TH, "How a program ends" }
                        td { class: TH, "a system call" }
                        td { class: TH, "calling ExitProcess" }
                    }
                }
            }
        }
    }
}

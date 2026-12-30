//! The tiles on the Linux and Windows pages: one per Linux distribution,
//! per Windows version, and per distribution WSL offers. Each says what it
//! is (the info button) and how to get the courses' tools there (the body,
//! RichText: `backticks`, `[[term]]`).
//!
//! Package names: Debian `qemu-user` (trixie), Fedora `qemu-user` and Arch
//! `qemu-user` were seen in the distributions' package indexes, 2026-12-24;
//! WSL names are from microsoft/WSL distributions/DistributionInfo.json of
//! that day. openSUSE's `qemu-linux-user` and every `bubblewrap` are from
//! knowledge, not checked; no qemu-user package was found for RHEL/EPEL.
use crate::app::Route;
use crate::components::{plain, RichText, Tile, TileGrid, NOTE_CLASS};
use dioxus::prelude::*;

#[derive(PartialEq)]
pub struct Distro {
    pub name: &'static str,
    /// One line on the tile: what this is.
    pub summary: &'static str,
    pub info: &'static str,
    pub body: &'static str,
}

pub static LINUX_DISTROS: [Distro; 7] = [
    Distro {
        name: "NixOS",
        summary: "Linux built from one configuration file; every change can be undone.",
        info: "A distribution configured entirely by one file: the system is built from that description, and every change can be rolled back. Packages come from nixpkgs, through `nix-shell` for a moment or the configuration for good.",
        body: "For a terminal with all the tools:\n\n`nix-shell -p binutils-unwrapped pkgsCross.aarch64-multiplatform.buildPackages.binutils-unwrapped qemu-user bubblewrap`\n\nThe Arm tools are called `aarch64-unknown-linux-gnu-as` and `-ld`. For good, put the same packages in `environment.systemPackages`.",
    },
    Distro {
        name: "Debian",
        summary: "The long-running volunteer distribution, stable, and the base of Ubuntu.",
        info: "One of the oldest distributions (1993), run by volunteers, known for a stable release every two years. Ubuntu, Kali and many others are built on it. Packages: `apt`.",
        body: "`sudo apt install binutils binutils-aarch64-linux-gnu qemu-user bubblewrap`\n\nThe Arm tools are called `aarch64-linux-gnu-as` and `aarch64-linux-gnu-ld`; [[qemu|qemu-aarch64]] runs Arm programs.",
    },
    Distro {
        name: "Ubuntu",
        summary: "Canonical's Debian-based distribution, the most common on desktops.",
        info: "Canonical's distribution, built on Debian: a release every six months and a long-term (LTS) one every two years. The most common distribution on desktops and in WSL. Packages: `apt`, as Debian.",
        body: "`sudo apt install binutils binutils-aarch64-linux-gnu qemu-user bubblewrap`\n\nThe same packages and program names as Debian: `aarch64-linux-gnu-as`, `aarch64-linux-gnu-ld`, [[qemu|qemu-aarch64]].",
    },
    Distro {
        name: "Fedora",
        summary: "Red Hat's community distribution, with recent software.",
        info: "Red Hat's community distribution: a release every six months with recent software, and the testing ground for RHEL. Packages: `dnf`.",
        body: "`sudo dnf install binutils binutils-aarch64-linux-gnu qemu-user bubblewrap`\n\nThe Arm tools are called `aarch64-linux-gnu-as` and `aarch64-linux-gnu-ld`. `qemu-user` holds [[qemu|qemu-aarch64]]; `qemu-user-static-aarch64` is a variant needing no libraries.",
    },
    Distro {
        name: "RHEL, Rocky, Alma",
        summary: "Enterprise Linux with ten years of support, and its free rebuilds.",
        info: "Red Hat Enterprise Linux, for companies, with ten years of support per release; Rocky Linux and AlmaLinux are free rebuilds of it. Packages: `dnf`, plus EPEL (Extra Packages for Enterprise Linux) for much that RHEL leaves out.",
        body: "First EPEL: `sudo dnf install epel-release` (on RHEL itself, see Fedora's EPEL page). Then:\n\n`sudo dnf install binutils binutils-aarch64-linux-gnu bubblewrap`\n\n[[qemu]]'s user-mode emulator is not part of RHEL; check `dnf search qemu-user`. Without it the x86-64 course runs, the Arm course does not (on an x86-64 machine).",
    },
    Distro {
        name: "Arch",
        summary: "A rolling distribution, set up by hand and always up to date.",
        info: "A rolling distribution: no releases, packages updated continuously. Installed and configured by hand, documented in the Arch Wiki. Packages: `pacman`.",
        body: "`sudo pacman -S binutils aarch64-linux-gnu-binutils qemu-user bubblewrap`\n\nThe Arm tools are called `aarch64-linux-gnu-as` and `aarch64-linux-gnu-ld`; [[qemu|qemu-aarch64]] runs Arm programs.",
    },
    Distro {
        name: "openSUSE",
        summary: "SUSE's community distribution: rolling Tumbleweed or Leap releases.",
        info: "SUSE's community distribution, in two forms: Tumbleweed (rolling) and Leap (releases, close to SUSE Linux Enterprise). Packages: `zypper`, configuration in YaST.",
        body: "`sudo zypper install binutils cross-aarch64-binutils qemu-linux-user bubblewrap`\n\nThe Arm tools are called `aarch64-suse-linux-as` and `aarch64-suse-linux-ld` - set them as `HW_APP_ARM_AS` and `HW_APP_ARM_LD` in the app's settings, since the app looks for other names.",
    },
];

pub static WINDOWS_VERSIONS: [Distro; 4] = [
    Distro {
        name: "Windows 11",
        summary: "The current Windows for Intel and AMD PCs.",
        info: "The current Windows for PCs, on Intel and AMD (x86-64) processors.",
        body: "WSL: `wsl --install`. The x86-64 course runs there directly; the Arm course needs [[qemu|qemu-aarch64]].\n\nWindows' own tools for x86-64: MASM (`ml64`) from Visual Studio, NASM, or GNU `as` and `ld` from MSYS2.",
    },
    Distro {
        name: "Windows 11 on Arm",
        summary: "Windows 11 for PCs with an Arm processor.",
        info: "Windows 11 for PCs with an Arm processor, such as the Snapdragon X laptops. It runs Arm programs directly and imitates x86-64 for older ones.",
        body: "WSL: `wsl --install`, and the Linux there is Arm too: the Arm course runs directly, with plain `as` and `ld`. The x86-64 course then needs `binutils-x86-64-linux-gnu` and [[qemu|qemu-x86_64]] (`qemu-user`).\n\nWindows' own tool for Arm: `armasm64` from Visual Studio.",
    },
    Distro {
        name: "Windows 10",
        summary: "The previous Windows, out of support since October 2025.",
        info: "The previous Windows; Microsoft's support ended on 14 October 2025 (longer only with paid Extended Security Updates).",
        body: "WSL: `wsl --install` from version 2004 (build 19041) on; check with `winver`. After that, as Windows 11.",
    },
    Distro {
        name: "Windows Server",
        summary: "Windows for servers; 2022 and 2025 are current.",
        info: "Windows for servers. 2022 and 2025 are current; WSL is there for running Linux tools, not as a server role.",
        body: "WSL: `wsl --install` on 2022 and 2025. Windows Server 2019 needs the manual way: enable the feature, then install a distribution from Microsoft's download page.",
    },
];

pub static WSL_DISTROS: [Distro; 7] = [
    Distro {
        name: "Ubuntu",
        summary: "The distribution wsl --install sets up by default.",
        info: "WSL's default: plain `wsl --install` installs it. `Ubuntu-24.04` and `Ubuntu-26.04` name one release. On a PC and on Arm.",
        body: "`wsl --install -d Ubuntu`, then inside:\n\n`sudo apt install binutils binutils-aarch64-linux-gnu qemu-user bubblewrap`",
    },
    Distro {
        name: "Debian",
        summary: "Debian in WSL: plain and stable.",
        info: "Debian's stable release in WSL. On a PC and on Arm.",
        body: "`wsl --install -d Debian`, then inside:\n\n`sudo apt install binutils binutils-aarch64-linux-gnu qemu-user bubblewrap`",
    },
    Distro {
        name: "Fedora",
        summary: "Fedora in WSL, with recent software.",
        info: "Fedora in WSL, by release: `FedoraLinux-45` is the current one, `FedoraLinux-44` the one before. On a PC and on Arm.",
        body: "`wsl --install -d FedoraLinux-45`, then inside:\n\n`sudo dnf install binutils binutils-aarch64-linux-gnu qemu-user bubblewrap`",
    },
    Distro {
        name: "AlmaLinux",
        summary: "A free rebuild of RHEL, in WSL.",
        info: "The free RHEL rebuild in WSL: `AlmaLinux-10`, `AlmaLinux-9`, `AlmaLinux-8`. On a PC and on Arm. Rocky Linux is offered as `RLCPlus-10` (CIQ's edition).",
        body: "`wsl --install -d AlmaLinux-10`, then inside:\n\n`sudo dnf install epel-release` and `sudo dnf install binutils binutils-aarch64-linux-gnu bubblewrap`\n\n[[qemu|qemu-user]] as on RHEL: check `dnf search qemu-user`.",
    },
    Distro {
        name: "Arch",
        summary: "Arch in WSL: rolling and minimal.",
        info: "Arch Linux in WSL, as `archlinux`. Only on a PC: there is no Arm build.",
        body: "`wsl --install -d archlinux`, then inside:\n\n`pacman -S binutils aarch64-linux-gnu-binutils qemu-user bubblewrap`",
    },
    Distro {
        name: "openSUSE",
        summary: "SUSE's community distribution, in WSL.",
        info: "`openSUSE-Tumbleweed` (rolling) or `openSUSE-Leap-16.1`. On a PC and on Arm. SUSE Linux Enterprise is offered too, on a PC only.",
        body: "`wsl --install -d openSUSE-Tumbleweed`, then inside:\n\n`sudo zypper install binutils cross-aarch64-binutils qemu-linux-user bubblewrap`",
    },
    Distro {
        name: "Kali",
        summary: "Debian-based, made for security testing, in WSL.",
        info: "Kali Linux, a Debian-based distribution with security-testing tools, as `kali-linux`. On a PC and on Arm.",
        body: "`wsl --install -d kali-linux`, then inside:\n\n`sudo apt install binutils binutils-aarch64-linux-gnu qemu-user bubblewrap`",
    },
];

/// An entry's path segment: "GNU as" -> "gnu-as", "RHEL, Rocky, Alma" ->
/// "rhel-rocky-alma".
pub fn slug(name: &str) -> String {
    name.to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// An entry by its path segment.
pub fn find(items: &'static [Distro], slug_: &str) -> Option<&'static Distro> {
    items.iter().find(|d| slug(d.name) == slug_)
}

/// Which pages a grid's tile titles link to, by the entry's slug: each kind
/// has its list, its parent page and the heading over its body text.
#[derive(Clone, Copy, PartialEq)]
pub enum TileLink {
    LinuxDistro,
    WindowsVersion,
    WindowsAssembler,
    WslDistro,
}

impl TileLink {
    pub fn route(self, slug: String) -> Route {
        match self {
            Self::LinuxDistro => Route::LinuxEntryPage { entry: slug },
            Self::WindowsVersion | Self::WindowsAssembler | Self::WslDistro => {
                Route::WindowsEntryPage { entry: slug }
            }
        }
    }

    pub fn items(self) -> &'static [Distro] {
        match self {
            Self::LinuxDistro => &LINUX_DISTROS,
            Self::WindowsVersion => &WINDOWS_VERSIONS,
            Self::WindowsAssembler => &WINDOWS_ASSEMBLERS,
            Self::WslDistro => &WSL_DISTROS,
        }
    }

    /// The system page the entry's tile sits on: its name and route.
    pub fn parent(self) -> (&'static str, Route) {
        match self {
            Self::LinuxDistro => ("Linux", Route::LinuxPage {}),
            Self::WindowsVersion | Self::WindowsAssembler | Self::WslDistro => {
                ("Windows", Route::WindowsPage {})
            }
        }
    }

    pub fn body_heading(self) -> &'static str {
        match self {
            Self::LinuxDistro => "The tools here",
            Self::WindowsVersion => "Assembly on it",
            Self::WindowsAssembler => "Getting and using it",
            Self::WslDistro => "Installing it in WSL",
        }
    }
}

/// A heading, then one tile per entry. With `link`, each tile title links
/// to that entry's own page and the tile shows only its one-line summary:
/// its text is on that page. Without, the body text follows the summary.
#[component]
pub fn DistroGrid(
    heading: &'static str,
    intro: &'static str,
    items: &'static [Distro],
    #[props(default)] link: Option<TileLink>,
) -> Element {
    rsx! {
        section { class: "flex flex-col gap-2",
            h2 { class: "text-lg font-semibold", "{heading}" }
            RichText { text: intro, class: "text-base-content/80" }
            TileGrid {
                for d in items {
                    Tile { key: "{d.name}", title: d.name, info: plain(d.info), to: link.map(|l| l.route(slug(d.name))),
                        // A linked tile shows only its summary: the text is on its page.
                        p { class: NOTE_CLASS, "{d.summary}" }
                        if link.is_none() {
                            RichText { text: d.body, class: "mb-1" }
                        }
                    }
                }
            }
        }
    }
}

/// On top of the Windows page: the assemblers that make Windows programs.
pub static WINDOWS_ASSEMBLERS: [Distro; 4] = [
    Distro {
        name: "MASM",
        summary: "Microsoft's own assembler, from Visual Studio.",
        info: "The Microsoft Macro Assembler, Microsoft's own: `ml64` for x86-64, `ml` for 32-bit x86, `armasm64` for Arm. Intel syntax with its own directives (`.code`, `.data`, [[proc|PROC]], `ENDP`) and a large macro language.",
        body: "Comes with Visual Studio, or the free Build Tools for Visual Studio (the C++ workload); run it in the x64 Native Tools Command Prompt.\n\n`ml64 hello.asm /link /subsystem:console /entry:main kernel32.lib`\n\n`ml64` assembles, then hands over to `link`, Microsoft's linker, which writes the `.exe`.",
    },
    Distro {
        name: "NASM",
        summary: "A free assembler for every system, with plain Intel syntax.",
        info: "The Netwide Assembler: free, open source, and the same on Windows, Linux and macOS. Intel syntax, plainer than MASM's: `[ ]` around every memory access, no types on labels.",
        body: "Installer from nasm.us; the linker comes from elsewhere - Microsoft's `link` (Visual Studio) or MinGW's.\n\n`nasm -f win64 hello.asm`, then `link hello.obj /subsystem:console /entry:main kernel32.lib`\n\n`-f win64` writes a Windows object file; `-f elf64` makes a Linux one from the same source.",
    },
    Distro {
        name: "GNU as",
        summary: "The assembler of the courses on this app, on Windows through MSYS2.",
        info: "The assembler the courses here use, built for Windows by MinGW-w64 and installed through MSYS2. AT&T syntax unless `.intel_syntax noprefix` switches to Intel, as the x86-64 course does.",
        body: "In an MSYS2 UCRT64 shell: `pacman -S mingw-w64-ucrt-x86_64-binutils`.\n\n`as hello.s -o hello.o`, then `ld hello.o -o hello.exe -e main -L/ucrt64/lib -lkernel32`\n\nThe instructions are the ones the courses teach; only the ending differs: `ExitProcess` instead of a system call.",
    },
    Distro {
        name: "FASM",
        summary: "A small assembler that writes the .exe itself.",
        info: "The flat assembler: small, free, and written in its own assembly language. Intel syntax; it writes the finished `.exe` itself, with no separate linker.",
        body: "Download from flatassembler.net; it comes with an editor, FASMW.\n\n`format PE64 console` as the first line, then `fasm hello.asm` makes `hello.exe` directly. Windows functions come in through its `import` macros.",
    },
];

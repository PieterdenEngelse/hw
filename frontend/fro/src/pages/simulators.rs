//! Simulators: programs that imitate a processor in software, so a program
//! can be run and watched step by step. The Assem page's Simulators tile
//! opens /assem/simulators, a tile per simulator; each title opens
//! /assem/simulators/:name with its text.
use crate::app::Route;
use crate::components::{plain, InfoButton, RichText, Tile, TileGrid, NOTE_CLASS};
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

pub struct Simulator {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    info: &'static str,
    /// The simulator's page, RichText: paragraphs split on a blank line.
    body: &'static str,
}

pub const INFO: &str = "A simulator imitates a processor in software: it holds the registers and memory as data and carries out a program one instruction at a time, so you can stop it anywhere and look at - or change - every register and every byte.\n\nThat makes it a good place to learn: no real machine of that kind is needed, and a mistake ends in a message, not a crash. It is slower than real hardware, and it shows what the instruction set architecture (ISA) promises, not the timing of a real chip. An emulator such as QEMU, which this app uses to run Arm programs on an x86-64 PC, runs programs fast but shows little of what happens inside.";

pub const SUMMARY: &str =
    "Programs that imitate a processor, so a program can be run and watched one instruction at a time.";

pub static SIMULATORS: [Simulator; 12] = [
    Simulator {
    slug: "cpulator",
    title: "CPUlator",
    summary: "A free simulator in the web browser: write, assemble and step through ARMv7, MIPS, Nios II or RISC-V programs.",
    info: "CPUlator: a free processor simulator that runs in the web browser, for 32-bit ARM (ARMv7), MIPS32, Nios II and RISC-V (RV32), with an editor, the GNU assembler built in, and step-by-step debugging.",
    body: "CPUlator is a free processor simulator that runs entirely in the web browser, at cpulator.01xz.net. It was written by Henry Wong at the University of Toronto for teaching computer organisation, and many university courses use it.\n\nISAs: 32-bit ARM (ARMv7), MIPS32, Nios II (Intel's soft processor for its FPGAs) and 32-bit RISC-V (RV32). It does not do AArch64 or x86-64, the two ISAs of this app's courses: the closest is ARMv7, the 32-bit ancestor of AArch64, with other registers (`r0` to `r15`) and other instructions.\n\nUse: pick a system - a bare processor, or a teaching board such as the DE1-SoC with its LEDs, switches and display simulated too - type a program into the editor, and Compile and Load. The assembler is GNU as, so the syntax is the same as in this app. Then run it, or step one instruction at a time, with breakpoints, the registers and memory in view and editable.\n\nIt also checks for typical mistakes while the program runs, such as a function that changes a register it should have kept, or a read of memory nothing was written to, and stops with a warning.\n\nIt needs nothing installed, so it works the same on every Linux distribution, on Windows and on macOS: any current browser will do. Programs stay in the browser; to keep one, save it to a file.\n\nOn your own computer, a 32-bit ARM program is built with a cross toolchain - an assembler and linker for ARM that run on an x86-64 PC - and run with `qemu-arm`, which carries out ARM instructions there, as `qemu-aarch64` does for this app's Arm course. With the GNU tools: `arm-linux-gnueabihf-as hello.s -o hello.o`, then `arm-linux-gnueabihf-ld hello.o -o hello`, then `qemu-arm ./hello`. The package `gcc-arm-linux-gnueabi` (soft float) or `gcc-arm-linux-gnueabihf` (hardware float) brings the C compiler with them; for assembly alone the binutils are enough, and `arm-linux-gnueabihf-gcc -nostdlib -static hello.s -o hello` does both steps in one. Float or not makes no difference to a program without C. On Linux a 32-bit ARM program makes a system call with its number in `r7` and `svc #0`: 4 is write, 1 is exit. A CPUlator program that uses a board's LEDs or display does not run this way; one that only computes does, once it ends with the exit call.\n\nPackages, cross tools and `qemu-arm`: Debian and Ubuntu `sudo apt install gcc-arm-linux-gnueabihf qemu-user` (or `binutils-arm-linux-gnueabihf` alone). Fedora and RHEL `sudo dnf install binutils-arm-linux-gnu gcc-arm-linux-gnu qemu-user`, with commands named `arm-linux-gnu-as` and so on. Arch `sudo pacman -S arm-none-eabi-binutils qemu-user`: the bare-metal tools `arm-none-eabi-as` and `-ld`, which also build such a program. openSUSE `sudo zypper install cross-arm-binutils qemu-linux-user`. NixOS `pkgsCross.armv7l-hf-multiplatform.buildPackages.binutils` and `qemu-user`; in this app's dev shell they are already there, as `armv7l-unknown-linux-gnueabihf-as` and `-ld`. Windows: in WSL, as on Ubuntu; Arm's own Arm GNU Toolchain also has Windows builds that assemble and link, but running the program needs Linux.",
    },
    Simulator {
        slug: "qemu-gdb",
        title: "QEMU and GDB",
        summary: "Not a teaching simulator, but the way to step through AArch64 and x86-64 programs, this app's two ISAs.",
        info: "QEMU runs a program for another processor (qemu-aarch64); with -g it waits for GDB, which then steps it one instruction at a time and shows the registers.",
        body: "CPUlator and most teaching simulators do not cover AArch64 or x86-64. For those two, the usual tools are an emulator plus a debugger. QEMU in user mode (`qemu-aarch64`, `qemu-x86_64`) carries out a Linux program for another processor on this one - this app runs its Arm exercises that way - and with `-g PORT` it stops before the first instruction and waits for GDB, the GNU debugger.\n\nFor an AArch64 program on an x86-64 PC: `qemu-aarch64 -g 1234 ./prog` in one terminal, and in another `gdb-multiarch ./prog`, then `target remote :1234`. `stepi` (`si`) runs one instruction, `info registers` (`i r`) shows them all, `x/8gx $sp` shows memory, `layout asm` and `layout regs` turn GDB into a split view with the code and the registers. An x86-64 program on an x86-64 PC needs no QEMU: `gdb ./prog`, then `starti` to stop at the first instruction.\n\nIt is less friendly than a simulator - no editor, no clickable memory - but it runs the real program, the same file the course builds, with real Linux system calls.\n\nPackages: Debian and Ubuntu `qemu-user` and `gdb-multiarch`; Fedora and RHEL `qemu-user` and `gdb` (built for all processors); Arch `qemu-user` and `gdb`; openSUSE `qemu-linux-user` and `gdb`; NixOS `qemu` and `gdb` (`pkgs.gdb` reads every processor). Windows: in WSL as on Ubuntu; for a Windows `.exe` itself, GDB from MSYS2 or x64dbg step through x86-64 code natively.",
    },
    Simulator {
        slug: "mars",
        title: "MARS",
        summary: "The MIPS Assembler and Runtime Simulator: a Java desktop program, the standard in MIPS courses.",
        info: "MARS (Missouri State University, 2005-2014): MIPS32 editor, assembler and simulator in Java, with step forward and back, register and memory views, and tools such as a bitmap display.",
        body: "MARS, the MIPS Assembler and Runtime Simulator, was written by Pete Sanderson and Kenneth Vollmar at Missouri State University from 2005; the last version, 4.5, came out in 2014. It is one Java file, `Mars4_5.jar`, and many university courses that teach MIPS use it.\n\nIt has an editor, an assembler for MIPS32 (with pseudo-instructions such as `li` and `la`), and a simulator that runs at a chosen speed or one instruction at a time - also backwards, undoing the last steps. Registers, coprocessor registers and memory are shown and can be edited. Programs talk to the outside through system calls: the number goes in `$v0`, then `syscall` - 1 prints an integer, 4 a string, 10 exits. These are SPIM's calls, not Linux's, so a MARS program does not run on a real MIPS Linux as it is. Tools add a bitmap display, a simulated keyboard and a cache simulator.\n\nIt runs wherever Java does: `java -jar Mars4_5.jar`, or a double-click on Windows. The Java runtime is `default-jre` on Debian and Ubuntu, `java-21-openjdk` on Fedora and RHEL, `jre-openjdk` on Arch, `java-21-openjdk` on openSUSE, `jre` on NixOS (`nix shell nixpkgs#jre`); on Windows, Eclipse Temurin or another OpenJDK build. The jar comes from the MARS page at Missouri State or its mirrors on GitHub.",
    },
    Simulator {
        slug: "spim",
        title: "SPIM and QtSpim",
        summary: "The oldest MIPS simulator (1990), by James Larus; QtSpim is its window version.",
        info: "SPIM: a MIPS32 simulator from 1990, used with Patterson and Hennessy's textbook. spim on the command line, QtSpim with windows for registers, memory and the program.",
        body: "SPIM - MIPS spelled backwards - was written by James Larus at the University of Wisconsin around 1990, and it went with Patterson and Hennessy's Computer Organization and Design for decades. spim is the command-line version; QtSpim (from 2010) shows the program, the registers and memory in windows, with run, step and breakpoints.\n\nIt simulates MIPS32 with the textbook's conventions: a program starts at the label `main`, after a small start-up routine SPIM loads first, and uses system calls with the number in `$v0` and `syscall` - the same numbers MARS later took over (1 print integer, 4 print string, 10 exit). It also simulates the delay slots of real MIPS if asked (`-delayed_branches`), which MARS hides by default.\n\nQtSpim releases are on SourceForge with a Windows installer, a Debian package and a macOS build. Debian and Ubuntu also have the command-line version as package `spim`; on Arch, QtSpim is in the AUR (`qtspim`); on Fedora, openSUSE and NixOS, use the SourceForge build or build it from source. On Windows, the installer is all that is needed.",
    },
    Simulator {
        slug: "rars",
        title: "RARS",
        summary: "MARS for RISC-V: the RISC-V Assembler and Runtime Simulator, a Java desktop program.",
        info: "RARS (2017 on): a fork of MARS for RISC-V, RV32 and RV64 with M, F and D. Editor, assembler, step forward and back, register and memory views.",
        body: "RARS, the RISC-V Assembler and Runtime Simulator, is a fork of MARS (by Benjamin Landers, from 2017) that replaces MIPS with RISC-V. It looks and works like MARS: an editor, an assembler, a simulator with speed control, single steps forwards and backwards, and editable views of the registers, the floating-point registers, the control and status registers and memory, plus MARS's tools (bitmap display, keyboard, cache simulator).\n\nIt handles RV32 and RV64 with the M, F and D extensions (multiply, single and double floating point), and pseudo-instructions such as `li`, `la` and `call`. System calls put the number in `a7` and execute `ecall`, like real RISC-V Linux, but with RARS's own numbers (1 print integer, 4 print string, 10 exit) beside some Linux ones (93 exit with a code, 64 write). A program that uses only the Linux numbers runs unchanged on real RISC-V Linux or under `qemu-riscv64`.\n\nIt is one Java file from the project's GitHub releases (TheThirdOne/rars): `java -jar rars.jar`. It needs a Java runtime, as MARS does: `default-jre` on Debian and Ubuntu, `java-21-openjdk` on Fedora, RHEL and openSUSE, `jre-openjdk` on Arch, `jre` on NixOS, Eclipse Temurin on Windows.",
    },
    Simulator {
        slug: "ripes",
        title: "Ripes",
        summary: "A visual RISC-V simulator that draws the processor's pipeline and caches while the program runs.",
        info: "Ripes: RISC-V editor, assembler and simulator that shows the processor as a diagram - single-cycle, 5-stage pipeline, dual-issue - with caches. Desktop program and a web version.",
        body: "Ripes, by Morten Borup Petersen, is a RISC-V simulator that shows the processor itself, not only the registers. You pick a processor model - single-cycle, a classic five-stage pipeline with or without forwarding and hazard detection, or dual-issue - and Ripes draws it as a diagram, with every wire's value and each instruction moving through the stages, clock by clock. Stalls and flushes are visible as they happen.\n\nIt has an editor for assembly (and C, with an external RISC-V GCC), and supports RV32 and RV64 with the M and C extensions. Beside the pipeline it simulates caches with a chosen size and layout and shows hits and misses, and it has simple I/O devices: LEDs, switches, a display. System calls use `a7` and `ecall`, with numbers like RARS's.\n\nThis is where the step from the instruction set to the microarchitecture becomes visible: the same program, the same results, but a different number of cycles on each processor model.\n\nDownloads from the project's GitHub releases (mortbopet/Ripes): an AppImage for any Linux distribution (Debian, Ubuntu, Fedora, Arch, openSUSE; on NixOS run it with `appimage-run`), a Windows build, a macOS build. There is also a web version at ripes.me that needs nothing installed.",
    },
    Simulator {
        slug: "venus",
        title: "Venus",
        summary: "A RISC-V simulator in the web browser, made for Berkeley's CS61C course.",
        info: "Venus: RV32IM editor and simulator in the browser (and as a Java jar), with step, step back, registers and memory. Its ecall puts the call number in a0, not a7.",
        body: "Venus is a RISC-V simulator that runs in the web browser, written by Keyhan Vakil and developed further for CS61C, Berkeley's course on computer architecture. The course's version is at venus.cs61c.org; it needs nothing installed and works the same on Linux, Windows and macOS.\n\nIt handles RV32I with the M extension. The Editor tab holds the program; the Simulator tab assembles it and runs it, one step at a time - also backwards - with breakpoints, all registers, and memory shown as words or bytes. Several files can be linked together, as real programs are.\n\nOne trap: Venus's system calls put the call number in `a0` and the argument in `a1` (1 print integer, 4 print string, 10 exit), where Linux, RARS and Ripes use `a7` for the number. A Venus program therefore does not run under `qemu-riscv32` as it is.\n\nThe CS61C version also comes as a Java jar for the command line (`java -jar venus.jar prog.s`), which runs a program and prints its output - useful for testing many programs at once, on any system with a Java runtime.",
    },
    Simulator {
        slug: "visual",
        title: "VisUAL and VisUAL2",
        summary: "ARM simulators from Imperial College London that draw what each instruction does, shifts and pointers included.",
        info: "VisUAL (2015) and VisUAL2: 32-bit ARM (a subset of the UAL syntax) for beginners, with pictures of shifts, memory accesses and branches. Java (VisUAL) and Electron (VisUAL2) desktop programs.",
        body: "VisUAL was written by Salman Arif at Imperial College London (2015) for the first-year ARM course there. It simulates a subset of 32-bit ARM in UAL syntax - the classic data-processing, load/store, branch and multiple-register instructions, without Thumb - and explains each instruction with a picture: how a barrel shift moves the bits, which address a load reads, where a branch goes. Pointers in registers can be drawn as arrows into memory. It also counts clock cycles roughly as an ARM7-class core would.\n\nVisUAL2 is Imperial's later rewrite (an Electron program) with a similar instruction set, a memory view, and step backwards.\n\nBoth are made for beginners, and both stop at 32-bit ARM: AArch64, this app's Arm course, has other registers and instructions, but the ideas - load/store, flags, shifts as part of an operand - carry over.\n\nVisUAL is a Java program with downloads for Linux, Windows and macOS on its project page, and needs a Java runtime (as for MARS); VisUAL2 has builds for Linux, Windows and macOS in its GitHub releases. On NixOS, a prebuilt Linux download usually needs `steam-run` to find its libraries.",
    },
    Simulator {
        slug: "spike",
        title: "Spike",
        summary: "The official RISC-V ISA simulator: the reference other RISC-V implementations are checked against.",
        info: "Spike (riscv-isa-sim): RISC-V International's reference simulator, all standard extensions, command line, with an interactive debug mode and the proxy kernel pk for running programs.",
        body: "Spike, short for the RISC-V ISA simulator (riscv-isa-sim), began at Berkeley and is now kept by RISC-V International. It is the golden model: what Spike does is, by agreement, what the specification means, and chip designers compare their hardware with it instruction by instruction.\n\nIt supports RV32 and RV64 with nearly every ratified extension, chosen with `--isa=rv64gcv` and the like. A program needs something underneath it; for user programs that is pk, the proxy kernel, which passes system calls on to the host: `spike pk ./prog`. With `-d` Spike starts in its debug mode: Enter runs one instruction, `reg 0` shows the registers of core 0, `mem 0x80000000` a memory word, `until pc 0 0x10074` runs to an address. It also boots full Linux images, and OpenOCD and GDB can attach to it.\n\nIt is a command-line tool, mainly for Linux and macOS. Build it from source (github.com/riscv-software-src/riscv-isa-sim) with a C++ compiler, plus riscv-pk built with a RISC-V cross compiler; NixOS has `spike` in nixpkgs, Arch has `spike` in the AUR, and most other distributions do not package it. On Windows, use WSL.",
    },
    Simulator {
        slug: "bochs",
        title: "Bochs",
        summary: "A whole x86 PC in software, with a built-in debugger: favoured for writing operating systems.",
        info: "Bochs: emulates an x86 PC - processor (16, 32 and 64-bit), BIOS, disks, screen - instruction by instruction, with a debugger that steps through boot code. Linux, Windows, macOS.",
        body: "Bochs (pronounced 'box') is an emulator of a complete x86 PC, written in C++ since 1994: the processor from 8086 to x86-64 with many extensions, the BIOS, memory, disks, keyboard and screen. Unlike QEMU or a virtual machine, it carries out every instruction in software, which makes it slow but exact, and lets its debugger stop anywhere.\n\nThat is why people writing an operating system or a boot loader use it: the debugger works from the very first instruction the BIOS runs, in real mode, through the switch to protected and long mode - the steps the 16-bit, IA-32 and x86-64 subtypes describe. `s` steps one instruction, `r` shows the general registers, `sreg` the segment registers, `creg` the control registers, `lb 0x7c00` breaks where a boot sector starts, `x /16bx 0x7c00` shows memory. A configuration file (`bochsrc`) describes the machine: memory, disk images, CPU model.\n\nIt is not a beginner's simulator for ordinary programs: it runs a whole machine, so a program needs an operating system or must be a boot sector itself.\n\nPackages: Debian and Ubuntu `bochs` and `bochs-x` (or `bochs-sdl`); Fedora `bochs`; Arch `bochs`; openSUSE `bochs`; NixOS `bochs`. Windows: the installer from the Bochs project on SourceForge. The debugger must be built in; the distributions' packages usually have it, sometimes as a separate `bochsdbg` program.",
    },
    Simulator {
        slug: "gem5",
        title: "gem5",
        summary: "A research simulator that models the timing of a processor, its caches and memory, for many ISAs.",
        info: "gem5: computer-architecture research simulator (2011, from M5 and GEMS). x86, Arm, RISC-V, SPARC, POWER and MIPS; models pipelines, caches and memory cycle by cycle. Linux and macOS.",
        body: "gem5 is the standard simulator of computer-architecture research, made in 2011 by merging M5 (University of Michigan) and GEMS (University of Wisconsin). Where the teaching simulators show what each instruction does, gem5 models how long it takes: you describe a processor - in-order or out-of-order, its pipeline widths, branch predictor, cache sizes and memory - and it runs a program on that design, cycle by cycle, and reports statistics such as cycles, cache misses and mispredicted branches.\n\nIt supports x86, Arm (AArch64 and 32-bit), RISC-V, SPARC, POWER and MIPS. In syscall-emulation mode it runs a single Linux program and passes its system calls to the host; in full-system mode it boots a whole operating system. A machine is described in a Python script.\n\nIt is a heavy tool - slow (a simulated second can take hours), and built from source - meant for questions like 'how much faster would this program be with a larger cache?', not for learning instructions.\n\nBuild it from gem5.org's sources with SCons, Python and a C++ compiler, on Linux (Ubuntu is the best-tested) or macOS; the project also publishes Docker images. Debian, Fedora, Arch and openSUSE do not package it. On Windows, use WSL.",
    },
    Simulator {
        slug: "emu8086",
        title: "emu8086",
        summary: "A Windows program that emulates the 16-bit 8086 with an assembler, single steps and flag views.",
        info: "emu8086: a commercial Windows 8086 emulator and assembler (MASM-like syntax) for beginners, with registers, flags, memory and simulated devices. 16-bit only; runs on Linux under Wine.",
        body: "emu8086 is a Windows program for learning 16-bit x86, the 8086 of the 16-bit x86 subtype: an editor, an assembler with a syntax close to MASM and TASM, and an emulator that steps through the program one instruction at a time, showing the registers, every flag, the stack and memory, and the original source line for each instruction. It comes with many small examples and tutorials, and simulated devices - a traffic light, a stepper motor, a printer - to drive with `out` instructions.\n\nPrograms are 16-bit DOS programs (`.com` or `.exe`) using DOS and BIOS services through `int 21h` and `int 10h`; what is learned there - registers, flags, addressing - carries over to IA-32 and x86-64, but the system calls and the segment arithmetic do not.\n\nIt is commercial shareware with a trial period, and has not changed much since the 2000s; many schools still use it.\n\nIt runs on Windows. On Linux - Debian, Ubuntu, Fedora, Arch, openSUSE, NixOS - it runs under Wine (package `wine` on all of them). Free alternatives for 16-bit code: DOSBox with a DOS assembler and debugger, or Bochs.",
    },
];

/// Links out, after a simulator's tile title on /assem/simulators:
/// (label, URL, what it opens), by the simulator's slug.
fn links(slug: &str) -> &'static [(&'static str, &'static str, &'static str)] {
    match slug {
        "cpulator" => &[
            ("Open", "https://cpulator.01xz.net/#1", "Open CPUlator in a new tab: the simulator itself, to pick a system and write a program"),
            ("Docu", "https://cpulator.01xz.net/doc/", "CPUlator's documentation, in a new tab"),
        ],
        _ => &[],
    }
}

/// On the Assem page: title, info and summary; the simulators are on the
/// page its title opens.
#[component]
pub fn SimulatorsTile() -> Element {
    rsx! {
        Tile { title: "Simulators", info: INFO, to: Route::SimulatorsPage {},
            p { class: NOTE_CLASS, "{SUMMARY}" }
        }
    }
}

/// /assem/simulators: the header's info button holds what a simulator is;
/// below, a tile per simulator, with its links out after the title.
#[component]
pub fn SimulatorsPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / Simulators"
            }
            div { class: "flex items-center gap-3",
                h1 { class: "text-2xl font-semibold", "Simulators" }
                InfoButton { title: "Simulators", body: INFO }
            }
            TileGrid {
                for s in SIMULATORS.iter() {
                    Tile {
                        key: "{s.slug}",
                        title: s.title,
                        info: plain(s.info),
                        to: Route::SimulatorPage { name: s.slug.to_string() },
                        after_title: rsx! {
                            span { class: "flex gap-3 text-sm",
                                for (label , url , what) in links(s.slug).iter() {
                                    a {
                                        key: "{url}",
                                        class: "link link-primary link-hover",
                                        href: *url,
                                        title: *what,
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "{label}"
                                    }
                                }
                            }
                        },
                        p { class: NOTE_CLASS, "{s.summary}" }
                    }
                }
            }
        }
    }
}

/// /assem/simulators/:name: one simulator, its text in newspaper columns.
#[component]
pub fn SimulatorPage(name: String) -> Element {
    let Some(s) = SIMULATORS.iter().find(|s| s.slug == name) else {
        return rsx! { PageNotFound { segments: vec!["assem".into(), "simulators".into(), name] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / "
                Link { class: "link link-primary link-hover", to: Route::SimulatorsPage {}, "Simulators" }
                " / {s.title}"
            }
            h1 { class: "text-2xl font-semibold", "{s.title}" }
            p { class: NOTE_CLASS, "{s.summary}" }
            div { class: "gap-8 md:columns-2 xl:columns-3", RichText { class: "mb-3", text: s.body } }
            crate::pages::sim_registers::SimTiles { slug: s.slug }
        }
    }
}

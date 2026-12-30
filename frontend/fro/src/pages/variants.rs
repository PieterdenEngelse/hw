//! The tiles on top of the Linux page: one per processor family Linux runs
//! on, each with its own assembly language. Every `exit` program here was
//! assembled with GNU as and run under qemu-user (exit code 42) on
//! 2026-12-24; change one only after running it again.
use crate::app::Route;
use crate::components::{RichText, Tile, TileGrid, NOTE_CLASS};
use crate::pages::distros::slug;
use dioxus::prelude::*;

#[derive(PartialEq)]
pub struct Variant {
    pub name: &'static str,
    /// One line on the tile: what this is.
    pub summary: &'static str,
    /// Where the processors are found, for the info button.
    pub info: &'static str,
    /// Registers, how to ask Linux, the tools (RichText).
    pub body: &'static str,
    /// A whole program that exits with code 42.
    pub exit: &'static str,
}

pub static VARIANTS: [Variant; 9] = [
    Variant {
        name: "x86-64",
        summary: "Intel and AMD's 64-bit instructions, in most PCs and servers.",
        info: "The 64-bit instruction set of Intel and AMD processors, in most PCs, laptops and servers. AMD designed it in 2000 as an extension of 32-bit x86; also called amd64 or x64. The x86-64 course here.",
        body: "16 registers of 64 bits: `rax`, `rbx`, `rcx`, `rdx`, `rsi`, `rdi`, `rbp`, `rsp`, `r8`-`r15`. Two operands, the first is overwritten. Ask Linux with `syscall`: the number in `rax`, arguments in `rdi`, `rsi`, `rdx`. GNU as writes AT&T syntax by default; `.intel_syntax noprefix` switches to Intel's.\n\nTools: plain `as` and `ld` on a PC; elsewhere `x86_64-linux-gnu-as` and [[qemu|qemu-x86_64]].",
        exit: "    .intel_syntax noprefix\n    .globl _start\n_start:\n    mov rax, 60      # exit\n    mov rdi, 42\n    syscall",
    },
    Variant {
        name: "x86 (32-bit)",
        summary: "The older 32-bit x86, of PCs before x86-64.",
        info: "The 32-bit x86 of the Intel 386 (1985) up to the early 2000s, also called i386 or i686. Few distributions still ship it; x86-64 processors run its programs.",
        body: "8 registers of 32 bits: `eax`, `ebx`, `ecx`, `edx`, `esi`, `edi`, `ebp`, `esp`. Ask Linux with `int 0x80`: the number in `eax`, arguments in `ebx`, `ecx`, `edx`. The numbers differ from x86-64: exit is 1, not 60.\n\nTools: the PC's own `as --32` and `ld -m elf_i386`; the program runs directly on a 64-bit PC.",
        exit: "    .intel_syntax noprefix\n    .globl _start\n_start:\n    mov eax, 1       # exit\n    mov ebx, 42\n    int 0x80",
    },
    Variant {
        name: "AArch64",
        summary: "64-bit Arm: phones, Apple Silicon Macs, the Raspberry Pi, servers.",
        info: "64-bit Arm: phones, tablets, Apple Silicon Macs, the Raspberry Pi 3 and later, and more and more servers (AWS Graviton, Ampere). Also called arm64. The Arm course here.",
        body: "31 registers of 64 bits, `x0`-`x30` (`w0`-`w30` are their lower halves). Three operands; memory only through load and store. Ask Linux with `svc #0`: the number in `x8`, arguments in `x0`-`x5`.\n\nTools: `aarch64-linux-gnu-as` and `-ld` on a PC (Debian package `binutils-aarch64-linux-gnu`), run with [[qemu|qemu-aarch64]].",
        exit: "    .globl _start\n_start:\n    mov x8, #93      // exit\n    mov x0, #42\n    svc #0",
    },
    Variant {
        name: "Arm 32-bit",
        summary: "The older 32-bit Arm, in early Raspberry Pis and embedded devices.",
        info: "The older 32-bit Arm (ARMv7 and before): the first Raspberry Pis, many routers and embedded boards. Also called armhf or armel. Microcontrollers run its Thumb form without Linux.",
        body: "16 registers of 32 bits, `r0`-`r15`; `r13` is the stack pointer, `r14` the link register, `r15` the program counter itself. Ask Linux with `svc #0`: the number in `r7`, arguments in `r0`-`r6`.\n\nTools: `arm-linux-gnueabihf-as` and `-ld` (Debian `binutils-arm-linux-gnueabihf`), run with [[qemu|qemu-arm]].",
        exit: "    .globl _start\n_start:\n    mov r7, #1       @ exit\n    mov r0, #42\n    svc #0",
    },
    Variant {
        name: "RISC-V",
        summary: "The open instruction set anyone may build.",
        info: "An open instruction set from Berkeley (2010): anyone may build it without a licence. Found in boards (VisionFive, Milk-V), microcontrollers and more and more chips. Small and regular, a good second assembly.",
        body: "32 registers `x0`-`x31`, written by their role: `zero` (always 0), `ra`, `sp`, `a0`-`a7` arguments, `t0`-`t6` temporaries, `s0`-`s11` saved. Ask Linux with `ecall`: the number in `a7`, arguments in `a0`-`a5`. Its numbers are AArch64's: exit is 93.\n\nTools: `riscv64-linux-gnu-as` and `-ld` (Debian `binutils-riscv64-linux-gnu`), run with [[qemu|qemu-riscv64]].",
        exit: "    .globl _start\n_start:\n    li a7, 93        # exit\n    li a0, 42\n    ecall",
    },
    Variant {
        name: "PowerPC / POWER",
        summary: "IBM's family, in POWER servers and older Macs.",
        info: "IBM's POWER servers, earlier Macs (until 2006) and game consoles (Wii, PlayStation 3, Xbox 360). Linux on POWER today is mostly 64-bit little-endian, ppc64le.",
        body: "32 registers written as bare numbers, `0`-`31`: `li 3, 42` puts 42 in register 3. Ask Linux with `sc`: the number in `r0`, arguments from `r3`. `.abiversion 2` marks the program for ppc64le's current ABI; without it the start address is read as a pointer to the code, and the program crashes.\n\nTools: `powerpc64le-linux-gnu-as` and `-ld` (Debian `binutils-powerpc64le-linux-gnu`), run with [[qemu|qemu-ppc64le]].",
        exit: "    .abiversion 2\n    .globl _start\n_start:\n    li 0, 1          # exit\n    li 3, 42\n    sc",
    },
    Variant {
        name: "s390x (IBM Z)",
        summary: "IBM's mainframe processors.",
        info: "IBM's mainframes, descendants of the System/360 of 1964 - still running banks and airlines. Linux on them is s390x.",
        body: "16 registers `%r0`-`%r15`. Ask Linux with `svc`: a small system call number is part of the instruction itself (`svc 1` is exit), arguments from `%r2`.\n\nTools: `s390x-linux-gnu-as` and `-ld` (Debian `binutils-s390x-linux-gnu`), run with [[qemu|qemu-s390x]].",
        exit: "    .globl _start\n_start:\n    lghi %r2, 42\n    svc 1            # exit",
    },
    Variant {
        name: "MIPS",
        summary: "A classic RISC design, in routers and embedded devices.",
        info: "A 1980s design from Stanford, once in SGI workstations, the PlayStation 1 and 2, and many routers. Much textbook assembly is MIPS. Its company moved to RISC-V in 2021.",
        body: "32 registers `$0`-`$31`, written by role: `$zero`, `$v0`, `$a0`-`$a3`, `$t0`-`$t9`, `$s0`-`$s7`, `$sp`, `$ra`. Ask Linux with `syscall`: the number in `$v0`, arguments in `$a0`-`$a3`. 32-bit MIPS numbers start at 4000: exit is 4001.\n\nTools: `mips-linux-gnu-as` and `-ld` (Debian `binutils-mips-linux-gnu`), run with [[qemu|qemu-mips]].",
        exit: "    .globl __start\n__start:\n    li $v0, 4001     # exit\n    li $a0, 42\n    syscall",
    },
    Variant {
        name: "LoongArch",
        summary: "Loongson's instruction set, from China.",
        info: "Loongson's own instruction set (2021), used in Chinese desktops and servers. Close to MIPS and RISC-V in style.",
        body: "32 registers `$r0`-`$r31`, written by role: `$zero`, `$ra`, `$sp`, `$a0`-`$a7`, `$t0`-`$t8`, `$s0`-`$s8`. Ask Linux with `syscall 0`: the number in `$a7`, arguments in `$a0`-`$a6`. Its numbers are AArch64's: exit is 93.\n\nTools: `loongarch64-linux-gnu-as` and `-ld`, run with [[qemu|qemu-loongarch64]].",
        exit: "    .globl _start\n_start:\n    li.w $a7, 93     # exit\n    li.w $a0, 42\n    syscall 0",
    },
];

/// A heading, then one tile per processor family, each with its exit program.
#[component]
pub fn VariantGrid() -> Element {
    rsx! {
        section { class: "flex flex-col gap-2",
            h2 { class: "text-lg font-semibold", "Assembly variants" }
            RichText {
                class: "text-base-content/80",
                text: "Linux runs on many processor families, and each has its own assembly language: its own instructions, registers and way to ask Linux for something. Each one's page holds a whole program that exits with code 42. GNU [[as]] and [[ld]] exist for all of them, and [[qemu]] (`qemu-user`) runs each on a PC.",
            }
            TileGrid {
                for v in VARIANTS.iter() {
                    // Only the summary: the text and the program are on its page.
                    Tile {
                        key: "{v.name}",
                        title: v.name,
                        info: v.info,
                        to: Route::LinuxEntryPage { entry: slug(v.name) },
                        p { class: NOTE_CLASS, "{v.summary}" }
                    }
                }
            }
        }
    }
}

/// A variant by its path segment ("risc-v").
pub fn find(slug_: &str) -> Option<&'static Variant> {
    VARIANTS.iter().find(|v| slug(v.name) == slug_)
}

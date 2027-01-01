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
    /// When set, the heading "Registers, system calls, tools" on the
    /// family's page makes each word a link to a modal with this text
    /// (RichText), in that order.
    pub parts: Option<&'static [&'static str; 3]>,
}

/// Arm 32-bit's modals behind "Registers", "system calls" and "tools".
static ARM32_PARTS: [&str; 3] = [
    "16 general registers of 32 bits, [[a32-all|r0 to r15]]. By the Arm calling convention ([[aapcs|AAPCS]]): [[a32-args|r0-r3]] carry a function's first four arguments and its return value, and a called function may overwrite them; [[a32-saved|r4-r11]] must be kept - a function that uses them saves and restores them; [[a32-ip|r12 (ip)]] is a scratch register the linker may use between calls; [[a32-r9|r9]] is reserved on some platforms. In [[thumb|Thumb]] code [[a32-fp|r7]] serves as frame pointer, in [[a32|A32]] code [[a32-fp|r11 (fp)]].\n\nThree have a fixed job. [[arm32-sp|r13 (sp)]] is the stack pointer; the [[stack]] grows downwards. [[arm32-lr|r14 (lr)]] is the link register: [[a32-bl|bl func]] puts the return address there, and [[a32-bx|bx lr]] returns. [[arm32-pc|r15 (pc)]] is the program counter itself - reading it gives the current instruction's address plus 8 (plus 4 in Thumb), writing it jumps.\n\nThe [[cpsr|CPSR]], the status register, holds the flags [[a32-flags|N, Z, C and V]] that compare and arithmetic instructions with an `s` ([[a32-setflags|adds, cmp]]) set and conditions ([[a32-cond|beq, movne]]) test; its [[a32-tbit|T bit]] says whether the processor runs A32 or Thumb, and its lowest five bits the [[a32-mode|mode]]: `0x10` [[a32-user|user]], `0x13` [[a32-svc|supervisor (SVC)]], `0x12` [[a32-irq|IRQ]], `0x11` [[a32-fiq|FIQ]], `0x17` [[a32-abort|abort]], `0x1B` [[a32-und|undefined]], `0x1F` [[a32-sys|system]].\n\nThe [[spsr|SPSR]], the saved program status register, is where the CPSR goes when an [[a32-exception|exception]] happens. Each exception mode - supervisor, IRQ, FIQ, abort, undefined - has its own SPSR, and also [[a32-banked|its own sp and lr]] (FIQ even its own `r8`-`r12`), so a handler does not overwrite the interrupted program's. On an [[interrupt]] the processor copies the CPSR into the IRQ mode's SPSR and switches to IRQ mode; the handler returns with [[a32-subs-pc|subs pc, lr, #4]], which also copies the SPSR back into the CPSR. User and system mode have no SPSR, and code in [[user-mode|user mode]] has no access to it: reading or writing it there ([[a32-mrs-msr|mrs r0, spsr]], [[a32-mrs-msr|msr spsr, r0]]) is [[unpredictable]] by the Arm specification, so the result cannot be relied on.\n\nA Linux program runs in user mode, so it never sees the SPSR or the mode bits change; that is the kernel's side. A simulator such as [[cpulator|CPUlator]], which starts the processor in supervisor mode as a reset does, shows `cpsr` and `spsr` side by side.\n\nWith a [[vfp|VFP]]/[[neon|NEON]] unit there are also [[a32-sreg|s0-s31]] (single), [[a32-dreg|d0-d31]] (double; 16 on [[vfpv3-d16|VFPv3-D16]] chips) and [[a32-qreg|q0-q15]] (128-bit NEON).\n\nIn [[as|GNU as]] syntax [[a32-comment|@]] starts a comment and [[a32-imm|#]] marks an immediate: `mov r0, #42`.",
    "A program asks Linux for something with `svc #0` (older name `swi`): the system call's number in `r7`, its arguments in `r0` to `r6`. The result comes back in `r0`; a value from -4095 to -1 is an error, the negated errno. This is the EABI convention every current distribution uses; the old OABI put the number in the instruction itself (`swi 0x900001`) and is gone.\n\nThe numbers are Arm 32-bit's own - not x86-64's and not AArch64's: 1 is exit, 3 read, 4 write. Writing a text: `mov r0, #1` (standard output), `ldr r1, =msg` (its address), `mov r2, #len`, `mov r7, #4`, `svc #0`. The full list is the Linux kernel's `arch/arm/tools/syscall.tbl`.\n\nOn Windows there are no such numbers: a 32-bit Arm Windows program called `kernel32.dll` functions, and Windows 11 24H2 no longer runs 32-bit Arm programs at all.",
    "On an x86-64 PC a 32-bit Arm program needs a cross assembler and linker, and qemu-user to run it: `arm-linux-gnueabihf-as exit.s -o exit.o`, `arm-linux-gnueabihf-ld exit.o -o exit`, `qemu-arm ./exit; echo $?` prints 42. `qemu-arm -g 1234 ./exit` waits for a debugger: `gdb-multiarch exit`, then `target remote :1234` and `stepi`.\n\nPackages: Debian and Ubuntu `binutils-arm-linux-gnueabihf`, `qemu-user` and `gdb-multiarch`. Fedora `binutils-arm-linux-gnu` (commands `arm-linux-gnu-as`, `-ld`) and `qemu-user`. Arch `arm-none-eabi-binutils` (bare-metal tools, `arm-none-eabi-as` and `-ld`, which build this program too) and `qemu-user`. openSUSE `cross-arm-binutils` and `qemu-linux-user`. NixOS `pkgsCross.armv7l-hf-multiplatform.buildPackages.binutils` and `qemu`. Windows: in WSL as on Ubuntu; Arm's own Arm GNU Toolchain also assembles and links on Windows, but running the program needs Linux.\n\nOn a 32-bit Arm board (Raspberry Pi OS 32-bit, Debian armhf) the plain `as` and `ld` build it and it runs directly; most 64-bit Arm Linux systems run it directly too.",
];

pub static VARIANTS: [Variant; 9] = [
    Variant {
        name: "x86-64",
        summary: "Intel and AMD's 64-bit instructions, in most PCs and servers.",
        info: "The 64-bit instruction set of Intel and AMD processors, in most PCs, laptops and servers. AMD designed it in 2000 as an extension of 32-bit x86; also called amd64 or x64. The x86-64 course here.",
        body: "16 registers of 64 bits: `rax`, `rbx`, `rcx`, `rdx`, `rsi`, `rdi`, `rbp`, `rsp`, `r8`-`r15`. Two operands, the first is overwritten. Ask Linux with `syscall`: the number in `rax`, arguments in `rdi`, `rsi`, `rdx`. GNU as writes AT&T syntax by default; `.intel_syntax noprefix` switches to Intel's.\n\nTools: plain `as` and `ld` on a PC; elsewhere `x86_64-linux-gnu-as` and [[qemu|qemu-x86_64]].",
        exit: "    .intel_syntax noprefix\n    .globl _start\n_start:\n    mov rax, 60      # exit\n    mov rdi, 42\n    syscall",
        parts: None,
    },
    Variant {
        name: "x86 (32-bit)",
        summary: "The older 32-bit x86, of PCs before x86-64.",
        info: "The 32-bit x86 of the Intel 386 (1985) up to the early 2000s, also called i386 or i686. Few distributions still ship it; x86-64 processors run its programs.",
        body: "8 registers of 32 bits: `eax`, `ebx`, `ecx`, `edx`, `esi`, `edi`, `ebp`, `esp`. Ask Linux with `int 0x80`: the number in `eax`, arguments in `ebx`, `ecx`, `edx`. The numbers differ from x86-64: exit is 1, not 60.\n\nTools: the PC's own `as --32` and `ld -m elf_i386`; the program runs directly on a 64-bit PC.",
        exit: "    .intel_syntax noprefix\n    .globl _start\n_start:\n    mov eax, 1       # exit\n    mov ebx, 42\n    int 0x80",
        parts: None,
    },
    Variant {
        name: "AArch64",
        summary: "64-bit Arm: phones, Apple Silicon Macs, the Raspberry Pi, servers.",
        info: "64-bit Arm: phones, tablets, Apple Silicon Macs, the Raspberry Pi 3 and later, and more and more servers (AWS Graviton, Ampere). Also called arm64. The Arm course here.",
        body: "31 registers of 64 bits, `x0`-`x30` (`w0`-`w30` are their lower halves). Three operands; memory only through load and store. Ask Linux with `svc #0`: the number in `x8`, arguments in `x0`-`x5`.\n\nTools: `aarch64-linux-gnu-as` and `-ld` on a PC (Debian package `binutils-aarch64-linux-gnu`), run with [[qemu|qemu-aarch64]].",
        exit: "    .globl _start\n_start:\n    mov x8, #93      // exit\n    mov x0, #42\n    svc #0",
        parts: None,
    },
    Variant {
        name: "Arm 32-bit",
        summary: "The older 32-bit Arm, in early Raspberry Pis and embedded devices.",
        info: "The older 32-bit Arm (ARMv7 and before): the first Raspberry Pis, many routers and embedded boards. Also called armhf or armel. Microcontrollers run its Thumb form without Linux.",
        body: "16 registers of 32 bits, `r0`-`r15`; `r13` is the stack pointer, `r14` the link register, `r15` the program counter itself. Ask Linux with `svc #0`: the number in `r7`, arguments in `r0`-`r6`.\n\nTools: `arm-linux-gnueabihf-as` and `-ld` (Debian `binutils-arm-linux-gnueabihf`), run with [[qemu|qemu-arm]].",
        exit: "    .globl _start\n_start:\n    mov r7, #1       @ exit\n    mov r0, #42\n    svc #0",
        parts: Some(&ARM32_PARTS),
    },
    Variant {
        name: "RISC-V",
        summary: "The open instruction set anyone may build.",
        info: "An open instruction set from Berkeley (2010): anyone may build it without a licence. Found in boards (VisionFive, Milk-V), microcontrollers and more and more chips. Small and regular, a good second assembly.",
        body: "32 registers `x0`-`x31`, written by their role: `zero` (always 0), `ra`, `sp`, `a0`-`a7` arguments, `t0`-`t6` temporaries, `s0`-`s11` saved. Ask Linux with `ecall`: the number in `a7`, arguments in `a0`-`a5`. Its numbers are AArch64's: exit is 93.\n\nTools: `riscv64-linux-gnu-as` and `-ld` (Debian `binutils-riscv64-linux-gnu`), run with [[qemu|qemu-riscv64]].",
        exit: "    .globl _start\n_start:\n    li a7, 93        # exit\n    li a0, 42\n    ecall",
        parts: None,
    },
    Variant {
        name: "PowerPC / POWER",
        summary: "IBM's family, in POWER servers and older Macs.",
        info: "IBM's POWER servers, earlier Macs (until 2006) and game consoles (Wii, PlayStation 3, Xbox 360). Linux on POWER today is mostly 64-bit little-endian, ppc64le.",
        body: "32 registers written as bare numbers, `0`-`31`: `li 3, 42` puts 42 in register 3. Ask Linux with `sc`: the number in `r0`, arguments from `r3`. `.abiversion 2` marks the program for ppc64le's current ABI; without it the start address is read as a pointer to the code, and the program crashes.\n\nTools: `powerpc64le-linux-gnu-as` and `-ld` (Debian `binutils-powerpc64le-linux-gnu`), run with [[qemu|qemu-ppc64le]].",
        exit: "    .abiversion 2\n    .globl _start\n_start:\n    li 0, 1          # exit\n    li 3, 42\n    sc",
        parts: None,
    },
    Variant {
        name: "s390x (IBM Z)",
        summary: "IBM's mainframe processors.",
        info: "IBM's mainframes, descendants of the System/360 of 1964 - still running banks and airlines. Linux on them is s390x.",
        body: "16 registers `%r0`-`%r15`. Ask Linux with `svc`: a small system call number is part of the instruction itself (`svc 1` is exit), arguments from `%r2`.\n\nTools: `s390x-linux-gnu-as` and `-ld` (Debian `binutils-s390x-linux-gnu`), run with [[qemu|qemu-s390x]].",
        exit: "    .globl _start\n_start:\n    lghi %r2, 42\n    svc 1            # exit",
        parts: None,
    },
    Variant {
        name: "MIPS",
        summary: "A classic RISC design, in routers and embedded devices.",
        info: "A 1980s design from Stanford, once in SGI workstations, the PlayStation 1 and 2, and many routers. Much textbook assembly is MIPS. Its company moved to RISC-V in 2021.",
        body: "32 registers `$0`-`$31`, written by role: `$zero`, `$v0`, `$a0`-`$a3`, `$t0`-`$t9`, `$s0`-`$s7`, `$sp`, `$ra`. Ask Linux with `syscall`: the number in `$v0`, arguments in `$a0`-`$a3`. 32-bit MIPS numbers start at 4000: exit is 4001.\n\nTools: `mips-linux-gnu-as` and `-ld` (Debian `binutils-mips-linux-gnu`), run with [[qemu|qemu-mips]].",
        exit: "    .globl __start\n__start:\n    li $v0, 4001     # exit\n    li $a0, 42\n    syscall",
        parts: None,
    },
    Variant {
        name: "LoongArch",
        summary: "Loongson's instruction set, from China.",
        info: "Loongson's own instruction set (2021), used in Chinese desktops and servers. Close to MIPS and RISC-V in style.",
        body: "32 registers `$r0`-`$r31`, written by role: `$zero`, `$ra`, `$sp`, `$a0`-`$a7`, `$t0`-`$t8`, `$s0`-`$s8`. Ask Linux with `syscall 0`: the number in `$a7`, arguments in `$a0`-`$a6`. Its numbers are AArch64's: exit is 93.\n\nTools: `loongarch64-linux-gnu-as` and `-ld`, run with [[qemu|qemu-loongarch64]].",
        exit: "    .globl _start\n_start:\n    li.w $a7, 93     # exit\n    li.w $a0, 42\n    syscall 0",
        parts: None,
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

//! The Laurie group of the Arm exercises (/exercises/arm/laurie): a tile per
//! item, each opening /exercises/:course/laurie/:item with its text in
//! sections. "MOV, Exit Syscall" explains a terminal session that builds a
//! 32-bit Arm program which exits with code 42; "ADD, SUB, MUL, set CPSR"
//! the arithmetic instructions and the flags.
//!
//! Checked on 2026-12-31 in the dev shell (armv7l-unknown-linux-gnueabihf
//! binutils and gcc 15.3, qemu-arm 10.2): the program exits with 42, 300
//! gives 44, `gcc hello.o` fails with the two errors shown, `-nostdlib
//! -static` and the `main` version work, `mov r0, #257` assembles as movw
//! on ARMv7 and fails with -march=armv5te, 256 gives 0, 248 is exit_group,
//! and without `mov r7, #1` the program dies with SIGILL (132) under qemu;
//! `gcc -nostdlib` alone here gives a pie, dynamically linked, that exits 42.
//!
//! "ADD, SUB, MUL, set CPSR", checked the same way on 2026-12-31: the program
//! exits 49, `sub r0, #3` works, `mul r0, r1, #3` fails with the error shown,
//! armv5te warns on `mul r0, r0, r1`, and NZCV read with mrs after each case
//! gives the exit codes quoted (8, 2, 6, 9, 6; 6 after a plain add; 15 after
//! msr), the mode bits 16, and `movlt` after `cmp 3, 5` exits 1.
use crate::app::Route;
use crate::components::{plain, RichText, Tile, TileGrid, NOTE_CLASS};
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

pub struct Item {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    info: &'static str,
    intro: &'static str,
    /// (heading, RichText, optional code block shown after the text).
    sections: &'static [(&'static str, &'static str, Option<&'static str>)],
}

pub static ITEMS: [Item; 2] = [Item {
    slug: "mov-exit-syscall",
    title: "MOV, Exit Syscall",
    summary: "A 32-bit Arm program that only exits with code 42: mov, the exit system call, and why linking it with gcc fails.",
    info: "A terminal session, step by step: a four-instruction 32-bit Arm program (mov r0, #42; mov r7, #1; swi 0), assembled with arm-linux-gnueabi-as, and the two errors arm-linux-gnueabi-gcc gives when it links it - with the three ways to link it that work.\n\nHow the session goes on: arm-linux-gnueabi-gcc hello.o -o hello -nostdlib links it without an error. -nostdlib leaves out gcc's C runtime - crt1.o with its own _start, and libc - so only the program's own _start is left and nothing asks for main. ls now shows three files: hello (the program), hello.o and hello.s.\n\nfile hello reports: ELF 32-bit LSB executable, ARM, EABI5 version 1 (SYSV), statically linked, BuildID[sha1]=... ELF is the Linux program format; 32-bit and ARM the processor; LSB little-endian; EABI5 the Arm ABI version; statically linked means no shared libraries and no dynamic loader are needed; the BuildID is a hash the linker adds so debuggers can match the program with its debug files.\n\nWhether -nostdlib alone gives a static program depends on the toolchain: Ubuntu's cross gcc in the session made a plain static executable, while a gcc that builds position-independent programs by default (as this app's dev shell does) makes a pie executable, dynamically linked, that still runs and exits with 42. Adding -static makes it a static program everywhere.\n\nvi hello then opens the program itself in the editor - a binary, shown as unreadable bytes; the source is hello.s. The session ends typing ./ to run it: ./hello, then echo $? prints 42. On an x86-64 PC it runs with qemu-arm ./hello.",
    intro: "A terminal session on an Arm machine (the prompt says `armvm`): a file `hello.s` with four instructions, assembled into an object file, then linked with `gcc` - which fails. Below: every line of the program, what `mov` and the exit system call do, why `gcc` refuses, and three ways that work. The program and every command here were run in this app's dev shell; the results quoted are real.",
    sections: &[
        (
            "What the screen shows",
            "`sudo apt-get install gcc-arm-linux-gnueabi` was typed and cancelled (`^C`): the package with the cross compiler for 32-bit Arm, soft-float, on Debian or Ubuntu. Then `vi hello.s` writes the program and `cat hello.s` shows it.\n\n`arm-linux-gnueabi-as hello.s -o hello.o` assembles it without a message - silence means success - and `ls` shows the new [[object-file|object file]] `hello.o` next to the source.\n\n`arm-linux-gnueabi-gcc hello.o -o hello` then tries to make a program of it and fails with two linker errors: `multiple definition of '_start'` and `undefined reference to 'main'`, ending in `collect2: error: ld returned 1 exit status`. The program is fine; the way it is linked is wrong.",
            None,
        ),
        (
            "The program, line by line",
            "[[gas-globl|.global _start]] makes the label `_start` visible outside this file. The linker looks for that name: it is where the program begins, the first instruction Linux runs.\n\n`.section .text` puts what follows into the [[gas-text|code section]], which is loaded read-and-execute. ([[gas-text|.text]] alone says the same.)\n\n`_start:` is a [[label]]: a name for the address of the next instruction.\n\n[[a32-args|mov r0, #42]] puts 42 into `r0`, the register that carries a system call's first argument - here the exit code.\n\n`mov r7, #1` puts 1 into `r7`, the register that carries the system call's number. 1 is `exit` on 32-bit Arm Linux.\n\n`swi 0` hands control to the kernel, which reads `r7`, sees `exit`, and ends the program with the code in `r0`. Nothing after it would ever run.",
            Some(".global _start\n\n.section .text\n\n_start:\n        mov r0, #42\n\n        mov r7, #1\n        swi 0"),
        ),
        (
            "MOV",
            "`mov` copies a value into a register: `mov rd, #immediate` a constant, `mov rd, rm` another register (`mov r1, r0`). It reads no memory and, without an `s`, leaves the flags alone; [[a32-setflags|movs]] sets N and Z from the value.\n\nThe [[a32-imm|#]] marks an immediate, a number inside the instruction itself. A32 instructions are 4 bytes, so a full 32-bit number cannot fit: the immediate is 8 bits, rotated right by an even amount. 42, 255, `0xFF00` and `0xFF000000` fit; 257 does not. Here 42 fits, and `objdump -d` shows `mov r0, #42` as the bytes `e3a0002a` - the last byte, `2a`, is 42.\n\nFor a number that does not fit, ARMv7 has `movw` (any 16-bit value into the low half, clearing the top) and `movt` (into the top half); GNU as for ARMv7 even turns `mov r0, #257` into `movw` by itself. For ARMv5 the same line fails: `Error: invalid constant (101) after fixup`. `ldr r0, =257` works everywhere: the assembler stores the number nearby and loads it. `mvn` moves the inverted value, so `mvn r0, #0` gives -1.\n\nIn AArch64, the course's Arm, `mov x0, 42` does the same job with 64-bit registers and wider immediates.",
            Some("$ objdump -d hello.o\n00000000 <_start>:\n   0:  e3a0002a   mov  r0, #42   @ 0x2a\n   4:  e3a07001   mov  r7, #1\n   8:  ef000000   svc  0x00000000"),
        ),
        (
            "The exit system call",
            "A [[system-call|system call]] is a program asking the kernel for something. On 32-bit Arm Linux (the EABI, which every current distribution uses) the rule is: the call's number in `r7`, its arguments in `r0` to `r6`, then `svc #0`; the result comes back in `r0`.\n\n`exit` is number 1 and takes one argument, the exit code. It never returns: the kernel ends the process, frees its memory, and passes the code to the parent - the shell, which shows it with `echo $?`. `exit_group` (248 on 32-bit Arm) ends every thread of the process; for a program with one thread the two are the same, and C's `exit()` uses `exit_group`.\n\nOnly the lowest 8 bits of the code survive: 42 stays 42, but 300 comes back as 44 (300 - 256) - tried here. By custom 0 means success and anything else an error.\n\nThe [[syscall-numbers|numbers]] differ per processor family: exit is 1 on 32-bit Arm and 32-bit x86, 93 on AArch64 and RISC-V, 60 on x86-64. A program written for one family's numbers does the wrong thing on another.",
            None,
        ),
        (
            "swi 0 and svc #0",
            "`swi` (software interrupt) is the old name of the instruction Arm now calls `svc` (supervisor call); GNU as accepts both and writes the same bytes, `ef000000` - `objdump` prints it back as `svc`. It switches the processor from [[a32-user|user mode]] to [[a32-svc|supervisor mode]] and jumps into the kernel.\n\nThe instruction has room for a 24-bit number. The old Linux convention (OABI) put the system call's number there, `swi 0x900001` for exit; the EABI ignores it and reads `r7` instead, so `swi 0`, `svc 0` and `svc #0` all work the same. AArch64's version is `svc #0` too, with the number in `x8`.",
            None,
        ),
        (
            "Assembling: arm-linux-gnueabi-as",
            "`arm-linux-gnueabi-as` is GNU as built for 32-bit Arm Linux - a [[cross-binutils|cross assembler]] when it runs on another processor. The name says the target: `arm` processor, `linux` system, `gnueabi` the soft-float ABI (floating-point values passed in integer registers). `gnueabihf` is the hard-float variant (Debian's armhf, Raspberry Pi OS); for a program with no floating point the two give the same code.\n\nIts output, `hello.o`, is an [[elf|ELF]] relocatable file: machine code, but not yet a program - the addresses are not final and nothing says where to start. `file hello.o` calls it `ELF 32-bit LSB relocatable, ARM`. Making a program of it is the linker's job.",
            None,
        ),
        (
            "Why gcc fails",
            "[[gcc|gcc]] is a compiler driver: given an object file, it calls the linker - but adds the C runtime. That includes `crt1.o` (or `Scrt1.o`), which has its own `_start`: it sets up the C library and then calls `main`, and links against libc.\n\nSo the linker sees two `_start`s, the program's and `crt1.o`'s: `multiple definition of '_start' ... first defined here`. And `crt1.o`'s `_start` calls a `main` that does not exist: `undefined reference to 'main'`. `collect2` is gcc's wrapper around `ld`, which reports that `ld` failed.\n\nNewer binutils add a warning when linking through gcc: `missing .note.GNU-stack section implies executable stack`. A line `.section .note.GNU-stack,\"\",%progbits` in the source says the stack need not be executable ([[gnu-stack|.note.GNU-stack]]).",
            Some("ld: hello.o: in function `_start':\n(.text+0x0): multiple definition of `_start';\n    .../crt1.o:(.text+0x0): first defined here\nld: .../crt1.o: in function `_start':\n(.text+0x34): undefined reference to `main'\ncollect2: error: ld returned 1 exit status"),
        ),
        (
            "Three ways that work",
            "1. Link with the linker itself, which adds nothing: `arm-linux-gnueabi-ld hello.o -o hello`. The result is a small static program that starts at `_start`. This is what this app's courses do.\n\n2. Tell gcc to leave the C runtime out: `arm-linux-gnueabi-gcc -nostdlib -static hello.o -o hello`. `-nostdlib` drops `crt1.o` and libc, `-static` asks for a program without the dynamic loader. (`-nostartfiles` alone is not enough: libc is still linked and fails.)\n\n3. Write a C-style `main` instead and let gcc's `_start` call it: `.global main`, `main:`, `mov r0, #42`, `bx lr` - `main` returns 42 in `r0`, and the C runtime passes it to `exit`. `arm-linux-gnueabi-gcc main.s -o main` then links normally, against the C library. All three exit with 42.",
            Some("    .global main\n    .text\nmain:\n    mov r0, #42     @ return value = exit code\n    bx lr           @ back to the C runtime, which calls exit"),
        ),
        (
            "Running it",
            "On an x86-64 PC: `qemu-arm ./hello`, then `echo $?` prints `42`. [[qemu|qemu-arm]] (qemu-user) runs each Arm instruction and passes the system call to the real kernel. A program linked dynamically (way 3) also needs the Arm C library: `qemu-arm -L /usr/arm-linux-gnueabi ./main` on Debian and Ubuntu, with the package `libc6-armel-cross`.\n\nOn a 32-bit Arm Linux (Raspberry Pi OS 32-bit, Debian armhf or armel) it runs directly: `./hello; echo $?`. On a 64-bit Arm Linux - such as the `armvm` in the screenshot - it runs directly if the processor and kernel still support 32-bit programs; many servers and newer cores (Apple's, recent Cortex-X) do not, and then `qemu-arm` is needed there too.\n\nTo step through it: `qemu-arm -g 1234 ./hello` and in another terminal `gdb-multiarch hello`, `target remote :1234`, `stepi`, `info registers`.",
            None,
        ),
        (
            "Getting the tools",
            "Debian and Ubuntu: `sudo apt install binutils-arm-linux-gnueabi qemu-user` (the screenshot's `gcc-arm-linux-gnueabi` brings gcc as well; `-gnueabihf` for hard-float). Fedora: `sudo dnf install binutils-arm-linux-gnu qemu-user`, with commands `arm-linux-gnu-as` and `arm-linux-gnu-ld`. Arch: `sudo pacman -S arm-none-eabi-binutils qemu-user` - bare-metal tools, `arm-none-eabi-as` and `-ld`, which build this program too, since it uses no library. openSUSE: `sudo zypper install cross-arm-binutils qemu-linux-user`. NixOS: `pkgsCross.armv7l-hf-multiplatform.buildPackages.binutils` and `qemu`; this app's dev shell has them as `armv7l-unknown-linux-gnueabihf-as` and `-ld`.\n\nWindows: in WSL, as on Ubuntu. Arm's own Arm GNU Toolchain has Windows builds that assemble and link, but running a Linux program needs Linux; and Windows itself never ran this program - a Windows Arm program calls `kernel32.dll`, not `svc`.",
            None,
        ),
        (
            "The same in AArch64",
            "This app's Arm course is AArch64, where the same program reads `mov x0, 42`, `mov x8, 93`, `svc #0`: 64-bit registers named [[x0|x0]] to `x30`, the system call number in [[x8|x8]], and exit is 93, not 1. No `#` is needed before an immediate, and comments are `//` instead of `@`. The course's first lesson builds exactly that, with Run.",
            None,
        ),
        (
            "Try it",
            "1. Change 42 to another code and run it: which numbers come back unchanged, and what does 256 give?\n\n2. Put `mov r0, #257` in, assemble with `-march=armv5te`, read the error; then without it, and look with `objdump -d` at what was made instead.\n\n3. Leave out `mov r7, #1`: `r7` is then 0, as Linux starts a program, and 0 is `restart_syscall`. Under `qemu-arm -strace` the call fails, and the program runs on past its last instruction into the zero bytes behind it - why does it end with an illegal instruction and `echo $?` showing 132?\n\n4. Link the original with `gcc` and read the two errors; then fix it each of the three ways.\n\n5. Write the AArch64 version and compare it with the course's first lesson.",
            None,
        ),
    ],
},
    Item {
        slug: "add-sub-mul-cpsr",
        title: "ADD, SUB, MUL, set CPSR",
        summary: "Arithmetic in 32-bit Arm - add, sub, mul - and the flags in the CPSR that an s on the instruction sets.",
        info: "A 32-bit Arm program that adds, subtracts and multiplies, and exits with the sum of the results, 49. Then the CPSR, the register holding the flags N, Z, C and V: why add, sub and mul leave it alone, how adds, subs and muls set it, what each flag means after a subtraction, how cmp and conditions such as movlt use it, and how mrs and msr read and write it - every result tried under qemu-arm.",
        intro: "The second item of the series builds on the first: the same four-line frame (`_start`, the exit system call), with arithmetic in between. The three instructions and the register that remembers what the last arithmetic found - the CPSR - each have a tile of their own below. Every program here was built and run in this app's dev shell (`armv7l-unknown-linux-gnueabihf-as`, `-ld`, `qemu-arm`); the exit codes quoted are real.",
        sections: &[],
    },
];

/// The item tiles on the Laurie group's page.
#[component]
pub fn LaurieTiles(course: &'static str) -> Element {
    rsx! {
        TileGrid {
            for it in ITEMS.iter() {
                Tile {
                    key: "{it.slug}",
                    title: it.title,
                    info: it.info,
                    to: Route::ExerciseItemPage {
                        course: course.to_string(),
                        group: "laurie".into(),
                        item: it.slug.to_string(),
                    },
                    p { class: NOTE_CLASS, "{it.summary}" }
                }
            }
        }
    }
}

/// /exercises/:course/:group/:item: one item, its sections in columns.
#[component]
pub fn ExerciseItemPage(course: String, group: String, item: String) -> Element {
    let found = crate::course::course(&course)
        .filter(|c| c.slug == "arm" && group == "laurie")
        .zip(ITEMS.iter().find(|i| i.slug == item));
    let Some((c, it)) = found else {
        return rsx! { PageNotFound { segments: vec!["exercises".into(), course, group, item] } };
    };
    let link = "link link-primary link-hover";
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: link, to: Route::ExercisesPage {}, "Exercises" }
                " / "
                Link {
                    class: link,
                    to: Route::ExercisesCoursePage {
                        course: c.slug.to_string(),
                    },
                    "{c.title}"
                }
                " / "
                Link {
                    class: link,
                    to: Route::ExercisesGroupPage {
                        course: c.slug.to_string(),
                        group: "laurie".into(),
                    },
                    "Laurie"
                }
                " / {it.title}"
            }
            h1 { class: "text-2xl font-semibold", "{it.title}" }
            p { class: NOTE_CLASS, "{it.summary}" }
            RichText { text: it.intro }
            if parts(it.slug).next().is_some() {
                TileGrid {
                    for p in parts(it.slug) {
                        Tile {
                            key: "{p.slug}",
                            title: p.title,
                            info: plain(p.info),
                            to: Route::ExercisePartPage {
                                course: c.slug.to_string(),
                                group: "laurie".into(),
                                item: it.slug.to_string(),
                                part: p.slug.to_string(),
                            },
                            p { class: NOTE_CLASS, "{p.summary}" }
                        }
                    }
                }
            }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for (h , text , code) in it.sections.iter() {
                    section { key: "{h}", class: "mb-4 break-inside-avoid",
                        h2 { class: "mb-1 text-lg font-semibold", "{h}" }
                        RichText { text: *text }
                        if let Some(code) = code {
                            pre { class: "mt-2 overflow-x-auto rounded bg-base-200 p-2 font-mono text-xs", "{code}" }
                        }
                    }
                }
            }
        }
    }
}

/// A part of an item: a tile on the item's page, and a page of its own
/// (/exercises/:course/laurie/:item/:part), built like an item.
pub struct Part {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    info: &'static str,
    intro: &'static str,
    sections: &'static [(&'static str, &'static str, Option<&'static str>)],
}

/// (item slug, part): the parts shown as tiles on an item's page.
///
/// ADD: the code from a screenshot pde gave (2026-12-31). Checked in the dev
/// shell: it assembles as shown (`//` comments included) to e3a00004
/// e2801003; run as is it ends with SIGILL, 132; with the exit lines it
/// exits 7; adds is e2901003, addeq 02801003, the register form e0801002;
/// #0x3fc assembles, #257 fails with the error quoted, #-3 becomes sub.
/// The second screenshot (add r1, r0, r2) exits 6 with the exit lines,
/// e0801002; with `lsl #1` e0801082, exit 8.
static PARTS: [(&str, Part); 4] = [
    (
    "add-sub-mul-cpsr",
    Part {
        slug: "add",
        title: "ADD",
        summary: "Adding a constant (4 + 3) and adding two registers (4 + 2): the programs, the manual's syntax lines, and the 32 bits each becomes.",
        info: "A short 32-bit Arm program: mov r0, #4, then add r1, r0, #3, so r1 holds 7. With it, as comments, the line from Arm's manual that describes the instruction, ADD{S}<c> <Rd>, <Rn>, #<const>: what the braces and angle brackets mean, the machine code e2801003 bit by bit, which constants fit, and why the program as shown does not end cleanly. Then the second form, add r1, r0, r2, which adds two registers, optionally with one shifted - all tried in the dev shell.",
        intro: "The code below comes from a screenshot of an editor: a program of four real lines, two of them comments. It computes 4 + 3 and leaves the 7 in `r1`. A second screenshot, further down, adds two registers instead. Every claim on this page was tried with `armv7l-unknown-linux-gnueabihf-as`, `-objdump` and `qemu-arm` in this app's dev shell.",
        sections: &[
            (
                "The code",
                r#"`.global _start` makes `_start` visible to the linker, which starts the program there. `_start:` is the [[entry-label|label]] for the instruction where the program starts - here the first one in the file, but it need not be: `ld` starts at `_start` wherever it stands. Any other name works too, if it is `.global` and the program is linked with `ld -e name`. There is no `.section .text`: GNU as puts code into `.text` unless told otherwise, so the line is not needed.

`mov r0, #4` puts 4 into `r0`.

The two comment lines first quote Arm's manual - the general form of the instruction - then say in plain words what this one does: `r1 = r0 + 3`.

`add r1, r0, #3` adds the constant 3 to `r0` and writes the sum into `r1`: 7. `r0` keeps its 4; the flags are untouched, since there is no `s`."#,
                Some(".global _start\n_start:\n    mov r0, #4\n\n    // ADD{S}<c> <Rd>, <Rn>, #<const>\n    // r1 = r0 + 3\n    add r1, r0, #3"),
            ),
            (
                "The syntax line",
                r#"`ADD{S}<c> <Rd>, <Rn>, #<const>` is how Arm's Architecture Reference Manual writes the immediate form of ADD. Braces mark something optional, angle brackets a placeholder to fill in.

`{S}`: an optional `s`. With it - `adds` - the instruction also [[a32-setflags|sets the flags]] N, Z, C and V from the result.

`<c>`: an optional [[a32-cond|condition]], such as `eq` or `lt`; the instruction then runs only when the flags fit it. Left out, it always runs. Both may be combined: `addseq`.

`<Rd>`: the destination register, here `r1`. `<Rn>`: the register added to, here `r0`.

`#<const>`: the [[a32-imm|immediate]], a number inside the instruction, here 3. The manual has further forms of ADD for a register as the second value (`add r1, r0, r2`) and for a shifted register (`add r1, r0, r2, lsl #2`)."#,
                None,
            ),
            (
                "The 32 bits",
                r#"`objdump -d` shows the instruction as the word `e2801003`. Split into its fields:

`1110` - the condition: always. `00` and `1` - a data-processing instruction with an immediate. `0100` - the operation: ADD. `0` - the S bit: flags not set. `0000` - Rn, `r0`. `0001` - Rd, `r1`. `0000 00000011` - the immediate: rotate 0, value 3.

Change one placeholder and one field changes: `adds r1, r0, #3` is `e2901003` (the S bit), `addeq r1, r0, #3` is `02801003` (condition `0000`, eq), and `add r1, r0, r2` is `e0801002` (no immediate bit, the last bits name `r2`)."#,
                Some("e2801003 = 1110 00 1 0100 0 0000 0001 0000 00000011\n           cond    I  ADD  S  Rn   Rd  rot  imm8\n                                r0   r1       = 3"),
            ),
            (
                "Which constants fit",
                r#"The 12 bits of the immediate are 8 bits of value and 4 bits of rotation: the value is rotated right by twice the rotation. So 3, 255 and 1020 (`0x3fc`, 255 rotated) fit, but 257 does not: `add r1, r0, #257` gives `Error: invalid constant (101) after fixup`. Unlike `mov`, which GNU as turns into `movw` for such a number, `add` has no way out: the number goes into a register first (`ldr r2, =257`, then `add r1, r0, r2`).

A negative constant is helped along: `add r1, r0, #-3` is assembled as `sub r1, r0, #3`, which does the same."#,
                None,
            ),
            (
                "Adding two registers",
                r#"A second screenshot shows the other common form: `mov r0, #4`, `mov r2, #2`, then `add r1, r0, r2`, highlighted in the editor - the line about to run when stepping. Now both values come from registers: `r1` = 4 + 2 = 6. With the three exit lines added (`mov r0, r1`, `mov r7, #1`, `swi 0`) the program exits with 6.

The manual writes this form `ADD{S}<c> <Rd>, <Rn>, <Rm>{, <shift>}`: `<Rm>` is the second register, and the optional `<shift>` shifts it before the addition. `{S}` and `<c>` mean the same as in the immediate form.

In the machine code, `e0801002`, the immediate bit is now 0, and the last 12 bits hold a shift (none, 0) and `Rm`, `0010` for `r2`. With a shift, `add r1, r0, r2, lsl #1` becomes `e0801082` and computes 4 + 2 * 2 = 8 (tried) - a multiply by a power of two for free.

There is no limit on the numbers here as there is for an immediate: `r2` may hold any 32-bit value, which is how a constant such as 257 is added after all."#,
                Some(".global _start\n_start:\n    mov r0, #4\n    mov r2, #2\n\n    add r1, r0, r2      // r1 = 6\n\ne0801002 = 1110 00 0 0100 0 0000 0001 00000 00 0 0010\n           cond    I  ADD  S  Rn   Rd  shift      Rm = r2"),
            ),
            (
                "Running it",
                r#"As shown, the program has no end: after the `add` the processor goes on to whatever bytes follow. Built with `as` and `ld` and run with `qemu-arm`, it dies with an illegal instruction - exit code 132. A program for Linux has to end with the exit system call.

Three lines more make it end and show the result: `mov r0, r1` puts the 7 where the exit code goes, then `mov r7, #1` and `swi 0`. Run, `echo $?` prints `7`.

In a simulator such as [[cpulator|CPUlator]] the missing exit matters less: you step to the `add` one instruction at a time and read `r1` = 7 in the register window."#,
                Some(".global _start\n_start:\n    mov r0, #4\n    add r1, r0, #3      // r1 = 7\n\n    mov r0, r1          // the exit code: 7\n    mov r7, #1          // exit\n    swi 0"),
            ),
            (
                "Comments",
                r#"The [[a32-comment|comment]] sign for 32-bit Arm in GNU as is `@`, but `//` works too, as in this code, and so does `/* ... */`. `//` has the advantage of being AArch64's comment sign as well, so a comment written that way reads the same in both."#,
                None,
            ),
            (
                "In the item's program",
                r#"The item's program uses ADD three times: `add r2, r0, r1` makes 5 + 7 = 12, and two more `add`s sum the three results into `r0`.

Two numbers in registers, then one of each instruction, each into a register of its own: `add r2, r0, r1` makes 5 + 7 = 12, `sub r3, r1, r0` makes 7 - 5 = 2, `mul r4, r0, r1` makes 5 * 7 = 35.

Then the three results are added into `r0`, the exit code: 12 + 2 + 35 = 49. Built with `as` and `ld` and run, `echo $?` prints `49`.

The exit code is a quick way to see one result without a debugger - but only its lowest 8 bits: a product of 400 comes back as 144."#,
                Some(".global _start\n.section .text\n_start:\n        mov r0, #5\n        mov r1, #7\n        add r2, r0, r1      @ r2 = 12\n        sub r3, r1, r0      @ r3 = 2\n        mul r4, r0, r1      @ r4 = 35\n        add r0, r2, r3      @ 14\n        add r0, r0, r4      @ 49: the exit code\n        mov r7, #1          @ exit\n        swi 0"),
            ),
            (
                "More forms of ADD",
                r#"Both take three operands: the destination register first, then the first value, then the second: `add rd, rn, op2` computes rn + op2, `sub rd, rn, op2` computes rn - op2. The order matters for `sub`: `sub r3, r1, r0` is r1 - r0.

The second value, operand 2, is a register, an [[a32-imm|immediate]] (`add r0, r1, #4`, with the same 8-bit-rotated rule as `mov`), or a register shifted on the way in: `add r0, r1, r2, lsl #2` is r1 + r2 * 4, in one instruction.

With two operands the destination is also the first value: `add r0, #1` is `add r0, r0, #1`.

`adc` also adds the carry flag, which is how numbers wider than 32 bits are added: the low words with `adds`, the high words with `adc`."#,
                None,
            ),
            (
                "The same in AArch64",
                r#"`add` looks alike with 64-bit registers: `add x2, x0, x1`, and `adds` sets the flags."#,
                None,
            ),
            (
                "Try it",
                r#"1. Add the exit lines and change the constant: which result comes back for `#255`, and what happens with `#256`?

2. Write `adds r1, r0, #3` and compare the machine code with `objdump -d`: which bit changed?

3. Try `#257`, read the error, and fix it with a register.

4. Use `add r1, r0, r0, lsl #1`: what does it compute from 4?"#,
                None,
            ),
        ],
    },
),
    (
        "add-sub-mul-cpsr",
        Part {
            slug: "sub",
            title: "SUB",
            summary: "Subtracting in 32-bit Arm: sub rd, rn, op2 computes rn - op2; rsb subtracts the other way round, sbc with the borrow.",
            info: "SUB, the subtraction of 32-bit Arm: the operand order, the second value as register, immediate or shifted register, the two-operand short form, rsb for the reverse and negation, and sbc for numbers wider than 32 bits.",
            intro: "The item's program subtracts once: `sub r3, r1, r0`, 7 - 5 = 2. This page holds what the item said about subtraction; every result was tried in the dev shell.",
            sections: &[
            (
                "In the item's program",
                r#"The item's program subtracts once: `sub r3, r1, r0` makes 7 - 5 = 2.

Two numbers in registers, then one of each instruction, each into a register of its own: `add r2, r0, r1` makes 5 + 7 = 12, `sub r3, r1, r0` makes 7 - 5 = 2, `mul r4, r0, r1` makes 5 * 7 = 35.

Then the three results are added into `r0`, the exit code: 12 + 2 + 35 = 49. Built with `as` and `ld` and run, `echo $?` prints `49`.

The exit code is a quick way to see one result without a debugger - but only its lowest 8 bits: a product of 400 comes back as 144."#,
                Some(".global _start\n.section .text\n_start:\n        mov r0, #5\n        mov r1, #7\n        add r2, r0, r1      @ r2 = 12\n        sub r3, r1, r0      @ r3 = 2\n        mul r4, r0, r1      @ r4 = 35\n        add r0, r2, r3      @ 14\n        add r0, r0, r4      @ 49: the exit code\n        mov r7, #1          @ exit\n        swi 0"),
            ),
            (
                "SUB",
                r#"Like `add`, `sub` takes the destination register first, then the first value, then the second: `sub rd, rn, op2` computes rn - op2. The order matters: `sub r3, r1, r0` is r1 - r0.

The second value, operand 2, is a register, an [[a32-imm|immediate]] (with the same 8-bit-rotated rule as `mov`), or a register shifted on the way in.

With two operands the destination is also the first value: `sub r0, #3` is `sub r0, r0, #3` (tried: 10, minus 3, plus 1 exits with 8)."#,
                None,
            ),
            (
                "RSB and SBC",
                r#"`rsb` subtracts the other way round, op2 - rn, so `rsb r0, r0, #0` negates `r0`. `sbc` also subtracts the borrow, the inverted carry flag, which is how numbers wider than 32 bits are subtracted: the low words with `subs`, the high words with `sbc`.

After `subs` Arm sets C when there was no borrow - the opposite of x86's carry flag; the set CPSR tile has the cases."#,
                None,
            ),
            (
                "The same in AArch64",
                r#"`sub` looks alike with 64-bit registers (`sub x3, x1, x0`), `subs` sets the flags, and C after a subtraction has the same no-borrow meaning."#,
                None,
            ),
            ],
        },
    ),
    (
        "add-sub-mul-cpsr",
        Part {
            slug: "mul",
            title: "MUL",
            summary: "Multiplying in 32-bit Arm: mul rd, rm, rs keeps the low 32 bits; only registers, mla, umull and smull, and division.",
            info: "MUL, the multiplication of 32-bit Arm: both values in registers, the low 32 bits of the product, the old rule that Rd and Rm differ, mla to multiply and add, umull and smull for all 64 bits, and sdiv and udiv.",
            intro: "The item's program multiplies once: `mul r4, r0, r1`, 5 * 7 = 35. This page holds what the item said about multiplication; every result was tried in the dev shell.",
            sections: &[
            (
                "In the item's program",
                r#"The item's program multiplies once: `mul r4, r0, r1` makes 5 * 7 = 35.

Two numbers in registers, then one of each instruction, each into a register of its own: `add r2, r0, r1` makes 5 + 7 = 12, `sub r3, r1, r0` makes 7 - 5 = 2, `mul r4, r0, r1` makes 5 * 7 = 35.

Then the three results are added into `r0`, the exit code: 12 + 2 + 35 = 49. Built with `as` and `ld` and run, `echo $?` prints `49`.

The exit code is a quick way to see one result without a debugger - but only its lowest 8 bits: a product of 400 comes back as 144."#,
                Some(".global _start\n.section .text\n_start:\n        mov r0, #5\n        mov r1, #7\n        add r2, r0, r1      @ r2 = 12\n        sub r3, r1, r0      @ r3 = 2\n        mul r4, r0, r1      @ r4 = 35\n        add r0, r2, r3      @ 14\n        add r0, r0, r4      @ 49: the exit code\n        mov r7, #1          @ exit\n        swi 0"),
            ),
            (
                "MUL",
                r#"`mul rd, rm, rs` multiplies two registers and keeps the lowest 32 bits of the product. Both values must be registers: `mul r0, r1, #3` fails with `Error: ARM register expected`, so a constant is loaded with `mov` first.

On ARMv5 and older, the destination had to differ from the first source: `mul r0, r0, r1` assembled for `-march=armv5te` gives `Warning: Rd and Rm should be different in mul`. From ARMv6 on it is allowed, and for ARMv7 it assembles silently (6 * 7 exits with 42).

`mla rd, rm, rs, rn` multiplies and adds rn in the same instruction. `umull` and `smull` keep all 64 bits of the product, in two registers, unsigned or signed. Division is younger: `sdiv` and `udiv` are optional in ARMv7-A and standard in ARMv8; older cores divide in a loop or a library function."#,
                None,
            ),
            (
                "The same in AArch64",
                r#"`mul` looks alike with 64-bit registers (`mul x4, x0, x1`), and division, `sdiv` and `udiv`, is always there."#,
                None,
            ),
            (
                "Try it",
                r#"1. Change the program so it exits with 7 * 6 - 5 + 3: which order of instructions do you need?

2. Try `mul r0, r1, #3`, read the error, and fix it with a `mov` first."#,
                None,
            ),
            ],
        },
    ),
    (
        "add-sub-mul-cpsr",
        Part {
            slug: "cpsr",
            title: "set CPSR",
            summary: "The CPSR and its flags N, Z, C and V: why add, sub and mul leave them alone, how an s sets them, cmp and conditions, mrs and msr.",
            info: "The CPSR, the register holding the flags N, Z, C and V: its fields, why add, sub and mul leave it alone, how adds, subs and muls set it, what each flag means after a subtraction, how cmp and conditions such as movlt use it, and how mrs and msr read and write it - every result tried under qemu-arm.",
            intro: "The register that remembers what the last arithmetic found, and how to set it on purpose. This page holds what the item said about the CPSR; every exit code quoted was tried in the dev shell.",
            sections: &[
            (
                "The CPSR",
                r#"The [[a32-flags|CPSR]], Current Program Status Register, is a 32-bit register that is not a number but a set of fields. The top four bits are the condition flags: N (bit 31, negative: the result's top bit), Z (bit 30, zero: the result was 0), C (bit 29, carry: an unsigned overflow) and V (bit 28, overflow: a signed overflow).

Below them: Q (saturation), the GE bits for the SIMD instructions, E (byte order), the A, I and F bits that mask interrupts, T ([[a32-tbit|Thumb]] state) and the five [[a32-mode|mode]] bits at the bottom. A program reads its mode as 10000 binary, 16: [[a32-user|user mode]] (tried: `mrs r0, cpsr` and `and r0, r0, #0x1f` exit with 16).

What a user-mode program may see and change of it is called the APSR, Application Program Status Register: the flags, Q and GE. Everything else needs a higher mode."#,
                None,
            ),
            (
                "Setting it: the s suffix",
                r#"`add`, `sub` and `mul` change only their destination register; the flags stay as they were. An `s` on the name - [[a32-setflags|adds, subs, muls]] - also sets the flags from the result. (On the first item's `movs` the same holds.)

Each case below was run, reading the flags with `mrs r0, apsr` and exiting with the top four bits, NZCV:

5 - 7 with `subs`: -2, negative, so N; and a borrow was needed, so C is clear. Exit 8, binary 1000.

7 - 5: 2, no borrow, so C is set. Exit 2, 0010.

5 - 5: 0, so Z, and no borrow, so C. Exit 6, 0110.

0x7FFFFFFF + 1 with `adds`: the largest positive signed number plus one becomes negative, so N and V. Exit 9, 1001.

0xFFFFFFFF + 1: wraps to 0, so Z and C. Exit 6, 0110.

The trap: after a subtraction Arm sets C when there was no borrow - the opposite of x86's carry flag. And an `add` without `s` after a `subs` leaves the `subs` flags in place (tried: still 6)."#,
                None,
            ),
            (
                "Compare and act on it",
                r#"`cmp r0, #5` subtracts and throws the result away: only the flags remain, as after `subs`. `cmn` adds, `tst` ands, `teq` exclusive-ors, all only for the flags. These four set the flags without any `s`.

Nearly every 32-bit Arm instruction can carry a [[a32-cond|condition]] and is then carried out only when the flags fit it: after `cmp r0, #5` with 3 in `r0`, `movlt r0, #1` runs and `movge r0, #2` does not (tried: exit 1). `lt` means signed less than, `ge` greater or equal; `eq` and `ne` test Z; `lo` and `hs` are the unsigned ones; `mi` and `pl` test N, `vs` and `vc` test V.

That is how short if-then pieces are written without a jump. `b` with a condition - `beq`, `bne`, `blt` - jumps the same way."#,
                Some("        mov r0, #3\n        cmp r0, #5          @ 3 - 5: N set, so lt holds\n        movlt r0, #1        @ runs\n        movge r0, #2        @ skipped\n        @ exit code 1"),
            ),
            (
                "Reading and writing it: mrs and msr",
                r#"[[a32-mrs-msr|mrs]] copies the status register into an ordinary register: `mrs r0, apsr` (or `mrs r0, cpsr`, the same here). Shifting right by 28 leaves NZCV as a number from 0 to 15, which is how the flags above were made visible as exit codes.

`msr` writes it. In user mode only the APSR part may change: `mov r0, #0xF0000000` and `msr APSR_nzcvq, r0` set all four flags (tried: reading back gives 15). The mode bits and interrupt masks belong to the kernel; a user-mode program cannot raise its own privilege this way.

In a debugger the flags are visible directly: `qemu-arm -g 1234 ./prog`, then `gdb-multiarch prog`, `target remote :1234`, `stepi` past a `subs`, and `info registers cpsr`."#,
                Some("        mov r0, #5\n        mov r1, #7\n        subs r2, r0, r1     @ 5 - 7: sets N, clears C\n        mrs r0, apsr        @ status register into r0\n        lsr r0, r0, #28     @ keep NZCV\n        mov r7, #1\n        swi 0               @ exit code 8 = 1000: N"),
            ),
            (
                "The same in AArch64",
                r#"AArch64 has the same four flags, in a register called NZCV rather than in a CPSR; `mrs x0, nzcv` reads it. `adds` and `subs` set the flags, and C after a subtraction has the same no-borrow meaning.

What AArch64 dropped is the condition on every instruction: only branches (`b.lt`) and a few instructions such as `csel` (pick one of two registers) and `cset` use one. Division, `sdiv` and `udiv`, is always there."#,
                None,
            ),
            (
                "Try it",
                r#"1. Run each flag case above yourself, then find two numbers whose `adds` sets both C and V.

2. Replace a `subs` with `sub` and see the exit code stay at what the flags were before.

3. Use `cmp` and conditional `mov`s to exit with the larger of two numbers - without any jump."#,
                None,
            ),
            ],
        },
    ),
];

fn parts(item: &str) -> impl Iterator<Item = &'static Part> + '_ {
    PARTS
        .iter()
        .filter(move |(i, _)| *i == item)
        .map(|(_, p)| p)
}

/// /exercises/:course/:group/:item/:part: one part of an item.
#[component]
pub fn ExercisePartPage(course: String, group: String, item: String, part: String) -> Element {
    let found = crate::course::course(&course)
        .filter(|c| c.slug == "arm" && group == "laurie")
        .zip(ITEMS.iter().find(|i| i.slug == item))
        .and_then(|(c, it)| parts(it.slug).find(|p| p.slug == part).map(|p| (c, it, p)));
    let Some((c, it, p)) = found else {
        return rsx! { PageNotFound { segments: vec!["exercises".into(), course, group, item, part] } };
    };
    let link = "link link-primary link-hover";
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: link, to: Route::ExercisesPage {}, "Exercises" }
                " / "
                Link {
                    class: link,
                    to: Route::ExercisesCoursePage {
                        course: c.slug.to_string(),
                    },
                    "{c.title}"
                }
                " / "
                Link {
                    class: link,
                    to: Route::ExercisesGroupPage {
                        course: c.slug.to_string(),
                        group: "laurie".into(),
                    },
                    "Laurie"
                }
                " / "
                Link {
                    class: link,
                    to: Route::ExerciseItemPage {
                        course: c.slug.to_string(),
                        group: "laurie".into(),
                        item: it.slug.to_string(),
                    },
                    "{it.title}"
                }
                " / {p.title}"
            }
            h1 { class: "text-2xl font-semibold", "{p.title}" }
            p { class: NOTE_CLASS, "{p.summary}" }
            RichText { text: p.intro }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for (h , text , code) in p.sections.iter() {
                    section { key: "{h}", class: "mb-4 break-inside-avoid",
                        h2 { class: "mb-1 text-lg font-semibold", "{h}" }
                        RichText { text: *text }
                        if let Some(code) = code {
                            pre { class: "mt-2 overflow-x-auto rounded bg-base-200 p-2 font-mono text-xs", "{code}" }
                        }
                    }
                }
            }
        }
    }
}

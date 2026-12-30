//! The Arm course: AArch64 (64-bit Arm) assembly for Linux, GNU as.
use super::{Course, Lesson, Section};

macro_rules! file {
    ($name:literal) => {
        include_str!(concat!("files/arm/", $name))
    };
}

pub static COURSE: Course = Course {
    slug: "arm",
    title: "Arm",
    intro: "AArch64 assembly, the 64-bit instruction set of Arm processors in phones, Apple Silicon Macs, the Raspberry Pi and more and more servers. Programs run on Linux; they are assembled with GNU as, and on a PC run under [[qemu|qemu-aarch64]], which imitates an Arm processor.",
    summary: "64-bit Arm assembly for Linux, for beginners.",
    run: super::RunHelp {
        steps: &[
            "aarch64-linux-gnu-as first.s -o first.o",
            "aarch64-linux-gnu-ld first.o -o first",
            "qemu-aarch64 ./first",
            "echo $?",
        ],
        note: "`echo $?` shows the exit code. On an Arm computer (a Raspberry Pi, an Arm server) the program runs without [[qemu]]: `./first`, and plain `as` and `ld` will do. The tool names differ per distribution; the table gives them.",
        install: &[
            ("Debian, Ubuntu", "`sudo apt install binutils-aarch64-linux-gnu qemu-user`"),
            ("Fedora, RHEL", "`sudo dnf install binutils-aarch64-linux-gnu qemu-user`"),
            ("Arch", "`sudo pacman -S aarch64-linux-gnu-binutils qemu-user`"),
            ("openSUSE", "`sudo zypper install cross-aarch64-binutils qemu-linux-user` - the tools are called `aarch64-suse-linux-as` and `aarch64-suse-linux-ld`"),
            ("NixOS", "`nix-shell -p pkgsCross.aarch64-multiplatform.buildPackages.binutils qemu` - the tools are called `aarch64-unknown-linux-gnu-as` and `aarch64-unknown-linux-gnu-ld`"),
            ("Windows", "Install WSL (`wsl --install` in PowerShell, which sets up Ubuntu), then follow the Debian, Ubuntu row inside it. The program is a Linux program; Windows itself cannot run it."),
        ],
    },
    lessons: &[
        Lesson {
            slug: "first",
            title: "Your first program",
            summary: "Registers, a system call, and an exit code.",
            sections: &[
                Section {
                    heading: "What assembly is",
                    body: "A processor runs instructions: small steps such as \"put 42 in a register\" or \"add these two\". Assembly language writes each instruction as one line of text. The assembler ([[as]]) turns the text into machine code, and the linker ([[ld]]) makes it a program Linux can start.\n\nNo library and no `main` here: the program starts at the [[label]] `_start`, and `.globl _start` lets the linker find it.",
                },
                Section {
                    heading: "Registers",
                    body: "Registers are [[register|the processor's own variables]]: 31 of them, [[x0]] to [[x30]], 64 bits each. `mov x0, #42` puts the number 42 in [[x0]]: destination first, and `#` marks a number.",
                },
                Section {
                    heading: "Asking Linux: svc",
                    body: "A program cannot stop itself; it asks the kernel. The number of the request goes in [[x8]] (93 is exit), its first argument in [[x0]], and `svc #0` hands over.\n\nThe exit code is what the program reports when it ends; the Run button shows it. Only 0-255 survive, so it is a handy way to see a small result.",
                },
            ],
            example: file!("01-first.s"),
            task: "End the program with exit code 7.",
            starter: file!("01-first.ex.s"),
            solution: file!("01-first.sol.s"),
        },
        Lesson {
            slug: "hello",
            title: "Hello, world",
            summary: "Text in the data section, and the write system call.",
            sections: &[
                Section {
                    heading: "Sections",
                    body: "`.text` holds the instructions, `.data` the data. `.ascii \"...\"` puts the bytes of a text there, and `\\n` is the newline. A [[label]] such as `msg:` names the address where those bytes start.\n\n`.equ len, . - msg` defines a constant: `.` means \"the address here\", right after the text, so the difference is its length.",
                },
                Section {
                    heading: "Getting an address",
                    body: "An instruction is 4 bytes, too small to hold a 64-bit address. `ldr x1, =msg` solves that: the assembler stores the address nearby (a literal pool) and the instruction loads it from there.",
                },
                Section {
                    heading: "write",
                    body: "System call 64 is write: [[x0]] is where to (1 is standard output, the screen), [[x1]] the address of the bytes, [[x2]] how many.",
                },
            ],
            example: file!("02-hello.s"),
            task: "Print \"Assembly!\" on its own line, then exit with code 0.",
            starter: file!("02-hello.ex.s"),
            solution: file!("02-hello.sol.s"),
        },
        Lesson {
            slug: "arithmetic",
            title: "Registers and arithmetic",
            summary: "add, sub and mul with three operands.",
            sections: &[
                Section {
                    heading: "Three operands",
                    body: "Arm arithmetic names the result separately: `add x1, x1, #4` means x1 = x1 + 4, `sub x3, x3, x1` means x3 = x3 - x1. The last operand can be a register or a number; the result can go anywhere, without overwriting the inputs.",
                },
                Section {
                    heading: "Multiplying",
                    body: "`mul x1, x1, x2` takes registers only, never a number: put the number in a register first. The same goes for `udiv` and `sdiv`, the divisions.",
                },
                Section {
                    heading: "Seeing the result",
                    body: "Until the lesson on printing numbers, move the result to `x0` and exit: the exit code is the answer (as long as it is 0-255).",
                },
            ],
            example: file!("03-arith.s"),
            task: "Compute 100 - 7 * 8 and exit with the result, 44.",
            starter: file!("03-arith.ex.s"),
            solution: file!("03-arith.sol.s"),
        },
        Lesson {
            slug: "memory",
            title: "Memory: load and store",
            summary: "ldr, str, and addresses with an offset.",
            sections: &[
                Section {
                    heading: "Load and store",
                    body: "Arm is a load-store design: arithmetic works on registers only, and memory is reached by two kinds of instruction. `ldr x1, [x4]` loads the 8 bytes at the address in x4; `str x1, [x4]` stores them. The square brackets mean \"the memory at this address\".",
                },
                Section {
                    heading: "Offsets",
                    body: "`[x4, #8]` is the address in x4 plus 8. With `a`, `b` and `sum` one `.quad` (8 bytes) apart, one register holding the address of `a` reaches all three.\n\nThe register sets the size: `x1` moves 8 bytes, `w1` (its lower half) 4, and `ldrb` / `strb` one byte.",
                },
            ],
            example: file!("04-memory.s"),
            task: "Swap the values of x and y in memory, then exit with x * 10 + y: 95 after the swap.",
            starter: file!("04-memory.ex.s"),
            solution: file!("04-memory.sol.s"),
        },
        Lesson {
            slug: "branches",
            title: "Compare and branch",
            summary: "cmp, the flags, and conditional branches.",
            sections: &[
                Section {
                    heading: "Flags",
                    body: "`cmp x1, x2` subtracts x2 from x1, throws the answer away and keeps only the flags: was it zero, negative, did it overflow. Ordinary `add` and `sub` leave the flags alone; `adds` and `subs` set them.",
                },
                Section {
                    heading: "Branches",
                    body: "A conditional branch reads the flags: `b.eq` (equal), `b.ne` (not equal), `b.lt` / `b.le` (less / or equal), `b.gt` / `b.ge` (greater / or equal), all for signed numbers. `b` always branches. The target is a label.\n\nAn if-else becomes: compare, branch past the \"then\" part when the condition fails, and end the \"then\" part with a `b` past the \"else\".",
                },
            ],
            example: file!("05-branch.s"),
            task: "Exit with the distance between a and b: a - b when a is larger, b - a otherwise. For 12 and 30 that is 18.",
            starter: file!("05-branch.ex.s"),
            solution: file!("05-branch.sol.s"),
        },
        Lesson {
            slug: "loops",
            title: "Loops",
            summary: "A counter, a branch back, and walking through bytes.",
            sections: &[
                Section {
                    heading: "A branch backwards",
                    body: "A loop is a conditional branch to an earlier label. Count in a register, add 1, `cmp` with the limit, and branch back while it is not reached.",
                },
                Section {
                    heading: "Walking through text",
                    body: "`.asciz` ends a text with a zero byte, as C does, so a program can find the end itself. `ldrb w3, [x1, x2]` loads the byte at x1 + x2 into w3.\n\n`cbz w3, counted` branches when w3 is zero, without a `cmp`; `cbnz` when it is not.",
                },
            ],
            example: file!("06-loops.s"),
            task: "Count the bytes of a zero-terminated text with a loop, then write the text with that count as its length.",
            starter: file!("06-loops.ex.s"),
            solution: file!("06-loops.sol.s"),
        },
        Lesson {
            slug: "functions",
            title: "The stack and functions",
            summary: "bl, ret, the link register, and where arguments go.",
            sections: &[
                Section {
                    heading: "bl and ret",
                    body: "`bl square` (branch with link) puts the address of the next instruction in `x30`, the link register, and branches; `ret` branches back to x30. A function that calls another overwrites x30, so it saves it first.",
                },
                Section {
                    heading: "The stack",
                    body: "`sp` points at the top of the stack, memory that grows downwards and must stay a multiple of 16. `stp x29, x30, [sp, #-16]!` lowers sp by 16 and stores two registers there; `ldp x29, x30, [sp], #16` loads them back and raises sp again.",
                },
                Section {
                    heading: "The calling convention",
                    body: "On Linux, arguments go in `x0` to `x7` and the result comes back in `x0`. A function may overwrite those and `x9`-`x15`, but must leave `x19`-`x28` as it found them - which is why the example keeps its first result in `x19`.",
                },
            ],
            example: file!("07-stack.s"),
            task: "Write the function print, which writes the zero-terminated text whose address is in x0.",
            starter: file!("07-stack.ex.s"),
            solution: file!("07-stack.sol.s"),
        },
        Lesson {
            slug: "numbers",
            title: "Printing a number",
            summary: "udiv, msub, and turning a number into digits.",
            sections: &[
                Section {
                    heading: "Digits from the right",
                    body: "The screen shows characters, not numbers. Dividing by 10 gives the last digit as the remainder; repeat on the quotient until it is 0. The digits come out right to left, so fill a buffer from its end backwards: `strb w3, [x1, #-1]!` lowers x1 by one, then stores there.",
                },
                Section {
                    heading: "udiv and msub",
                    body: "`udiv x2, x0, x4` gives the quotient only. The remainder is x0 - x2 * x4, which `msub x3, x2, x4, x0` computes in one instruction. Dividing by zero gives 0 on Arm instead of crashing.\n\nAdding `'0'` (48) to a digit 0-9 gives its character. `.bss` with `.skip 32` reserves 32 bytes of zeros that take no room in the program file.",
                },
            ],
            example: file!("08-numbers.s"),
            task: "Add up 1 + 2 + ... + 100 with a loop, then print the sum in decimal with a newline.",
            starter: file!("08-numbers.ex.s"),
            solution: file!("08-numbers.sol.s"),
        },
    ],
};

//! The Intel course: x86-64 assembly for Linux and Windows, GNU as in Intel
//! syntax. Sections that read the same on both systems are consts below.
use super::{Course, Lesson, RunHelp, Section, WinCourse, WinLesson};

macro_rules! file {
    ($name:literal) => {
        include_str!(concat!("files/intel/", $name))
    };
}

/// A lesson's Windows programs: the same names, in files/intel/windows/.
macro_rules! win {
    ($n:literal) => {
        (
            include_str!(concat!("files/intel/windows/", $n, ".s")),
            include_str!(concat!("files/intel/windows/", $n, ".ex.s")),
            include_str!(concat!("files/intel/windows/", $n, ".sol.s")),
        )
    };
}

const fn win_lesson(
    files: (&'static str, &'static str, &'static str),
    summary: Option<&'static str>,
    sections: Option<&'static [Section]>,
    task: Option<&'static str>,
) -> WinLesson {
    WinLesson {
        summary,
        sections,
        task,
        example: files.0,
        starter: files.1,
        solution: files.2,
    }
}

pub static COURSE: Course = Course {
    slug: "intel",
    title: "x86-64",
    intro: "Assembly language for x86-64, the instruction set architecture (ISA) of the Intel and AMD processors in most PCs and servers. On Linux the programs ask the kernel to print and to end with system calls; they are assembled with GNU as in Intel syntax (`.intel_syntax noprefix`), the order `instruction destination, source`.",
    summary: "x86-64 assembly for Linux and Windows in Intel syntax, for beginners.",
    windows: WinCourse {
        intro: "Assembly language for x86-64, the instruction set architecture (ISA) of the Intel and AMD processors in most PCs and servers. On Windows the programs call functions in `kernel32.dll` to print and to end; they are assembled with GNU as in Intel syntax (`.intel_syntax noprefix`), the order `instruction destination, source`, and linked into an `.exe`.",
        run: RunHelp {
            steps: &[
                "printf 'LIBRARY kernel32.dll\\nEXPORTS\\nExitProcess\\nGetStdHandle\\nWriteFile\\n' > kernel32.def",
                "dlltool -d kernel32.def -l libkernel32.a",
                "as first.s -o first.o",
                "ld first.o libkernel32.a -o first.exe -e _start --subsystem console",
                "./first.exe",
                "echo $?",
            ],
            note: "Run these in the MSYS2 UCRT64 terminal. The first two lines make, once, the import library that tells the linker which functions `kernel32.dll` has; the app does the same for every run. `echo $?` shows the exit code; in PowerShell run `.\\first.exe` and then `$LASTEXITCODE`. On Linux the same steps build the program with the `x86_64-w64-mingw32-` tools (`x86_64-w64-mingw32-as` and so on), and `wine first.exe` runs it.",
            install: &[
                ("Windows", "MSYS2 (msys2.org), then in its UCRT64 terminal `pacman -S mingw-w64-ucrt-x86_64-binutils`. This works on Windows on Arm too, which runs x86-64 programs."),
                ("Debian, Ubuntu", "To build on Linux and run with Wine: `sudo apt install binutils-mingw-w64-x86-64 wine`"),
                ("Fedora, RHEL", "`sudo dnf install mingw64-binutils wine`"),
                ("Arch", "`sudo pacman -S mingw-w64-binutils wine`"),
                ("openSUSE", "`sudo zypper install mingw64-cross-binutils wine`"),
                ("NixOS", "`nix-shell -p pkgsCross.mingwW64.buildPackages.binutils wine64`"),
            ],
        },
    },
    run: RunHelp {
        steps: &["as first.s -o first.o", "ld first.o -o first", "./first", "echo $?"],
        note: "`echo $?` shows the exit code. This works as is on any Intel or AMD PC with Linux. On an Arm computer use `x86_64-linux-gnu-as` and `x86_64-linux-gnu-ld` and run the program with `qemu-x86_64 ./first`.",
        install: &[
            ("Debian, Ubuntu", "`sudo apt install binutils`"),
            ("Fedora, RHEL", "`sudo dnf install binutils`"),
            ("Arch", "`sudo pacman -S binutils`"),
            ("openSUSE", "`sudo zypper install binutils`"),
            ("NixOS", "`nix-shell -p binutils`"),
            ("Windows", "Install WSL (`wsl --install` in PowerShell, which sets up Ubuntu), then follow the Debian, Ubuntu row inside it. This is the Linux version of the program; Windows itself runs the Windows version."),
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
                REGISTERS,
                Section {
                    heading: "Asking Linux: syscall",
                    body: "A program cannot stop itself; it asks the kernel. The number of the request goes in [[rax]] (60 is exit), its first argument in [[rdi]], and `syscall` hands over.\n\nThe exit code is what the program reports when it ends; the Run button shows it. Only 0-255 survive, so it is a handy way to see a small result.",
                },
            ],
            example: file!("01-first.s"),
            task: "End the program with exit code 7.",
            starter: file!("01-first.ex.s"),
            solution: file!("01-first.sol.s"),
            windows: win_lesson(
                win!("01-first"),
                Some("Registers, a call to Windows, and an exit code."),
                Some(&[
                    Section {
                        heading: "What assembly is",
                        body: "A processor runs instructions: small steps such as \"put 42 in a register\" or \"add these two\". Assembly language writes each instruction as one line of text. The assembler ([[as]]) turns the text into machine code, and the linker ([[ld]]) makes it a program Windows can start, an `.exe`.\n\nNo C runtime and no `main` here: the program starts at the [[label]] `_start`, and `.globl _start` lets the linker find it.",
                    },
                    REGISTERS,
                    Section {
                        heading: "Asking Windows: ExitProcess",
                        body: "A program cannot stop itself; it asks the operating system. Windows has no fixed numbers for that, as Linux has: a program calls functions in `kernel32.dll`, a library every Windows program gets. `ExitProcess` ends the program; its first argument goes in [[rcx]], and `call ExitProcess` jumps to it.\n\nThe exit code is what the program reports when it ends; the Run button shows it. Windows keeps all 32 bits of it.",
                    },
                    Section {
                        heading: "Room on the stack",
                        body: "Windows functions expect two things when they are called: 32 bytes of free room on the [[stack]] that they may use (the shadow space), and the stack pointer `rsp` at a multiple of 16. At `_start` it is 8 off, so `sub rsp, 40` - 32 bytes of room plus 8 - takes care of both. The lesson on the stack explains it.",
                    },
                ]),
                None,
            ),
        },
        Lesson {
            slug: "hello",
            title: "Hello, world",
            summary: "Text in the data section, and the write system call.",
            sections: &[
                SECTIONS,
                COUNTING,
                Section {
                    heading: "write",
                    body: "System call 1 is write: [[rdi]] is where to (1 is standard output, the screen), [[rsi]] the address of the bytes, [[rdx]] how many. `lea rsi, [rip + msg]` computes the address of `msg` - `lea` calculates an address without reading memory.",
                },
            ],
            example: file!("02-hello.s"),
            task: "Print \"Assembly!\" on its own line, then exit with code 0.",
            starter: file!("02-hello.ex.s"),
            solution: file!("02-hello.sol.s"),
            windows: win_lesson(
                win!("02-hello"),
                Some("Text in the data section, and WriteFile."),
                Some(&[
                    SECTIONS,
                    COUNTING,
                    Section {
                        heading: "WriteFile",
                        body: "Writing takes two functions. `GetStdHandle` with -11 returns the handle of standard output (the screen) in [[rax]]. `WriteFile` then takes five arguments: [[rcx]] the handle, [[rdx]] the address of the bytes, `r8` how many, `r9` the address of a place where it reports how many it wrote, and a fifth that has no register left: it goes on the stack just above the 32 bytes of room, at `[rsp + 32]` - 0 here.\n\nSo this program makes 56 bytes of room: 32, the fifth argument, the count, and 8 to keep `rsp` a multiple of 16. `lea rdx, [rip + msg]` computes the address of `msg` - `lea` calculates an address without reading memory.",
                    },
                ]),
                None,
            ),
        },
        Lesson {
            slug: "arithmetic",
            title: "Registers and arithmetic",
            summary: "add, sub and imul on registers.",
            sections: &[
                TWO_OPERANDS,
                MULTIPLYING,
                Section {
                    heading: "Seeing the result",
                    body: "Until the lesson on printing numbers, move the result to `rdi` and exit: the exit code is the answer (as long as it is 0-255).",
                },
            ],
            example: file!("03-arith.s"),
            task: "Compute 100 - 7 * 8 and exit with the result, 44.",
            starter: file!("03-arith.ex.s"),
            solution: file!("03-arith.sol.s"),
            windows: win_lesson(
                win!("03-arith"),
                None,
                Some(&[
                    TWO_OPERANDS,
                    MULTIPLYING,
                    Section {
                        heading: "Seeing the result",
                        body: "Until the lesson on printing numbers, move the result to `rcx` and call `ExitProcess`: the exit code is the answer.",
                    },
                ]),
                None,
            ),
        },
        Lesson {
            slug: "memory",
            title: "Memory: load and store",
            summary: "Square brackets, .quad, and moving between memory and registers.",
            sections: &[
                Section {
                    heading: "Square brackets",
                    body: "Square brackets mean \"the memory at this address\". `mov rax, [rip + a]` loads the 8 bytes at `a` into `rax`; `mov [rip + sum], rax` stores them. Without brackets you get the address itself.\n\n`rip + a` is the address of `a` counted from the current instruction, the usual way to reach data in x86-64.",
                },
                Section {
                    heading: "Sizes",
                    body: "`.quad 20` reserves 8 bytes holding 20; `.long` is 4 bytes, `.word` 2, `.byte` 1. The register sets the size of a load: `rax` moves 8 bytes, `eax` 4, `al` 1.",
                },
                Section {
                    heading: "One memory operand",
                    body: "An instruction can read or write memory on one side only: `add rax, [rip + b]` is fine, but memory to memory is not. Copying a value from one place to another always goes through a register.",
                },
            ],
            example: file!("04-memory.s"),
            task: "Swap the values of x and y in memory, then exit with x * 10 + y: 95 after the swap.",
            starter: file!("04-memory.ex.s"),
            solution: file!("04-memory.sol.s"),
            windows: win_lesson(win!("04-memory"), None, None, None),
        },
        Lesson {
            slug: "branches",
            title: "Compare and branch",
            summary: "cmp, the flags, and conditional jumps.",
            sections: &[
                Section {
                    heading: "Flags",
                    body: "`cmp rbx, rcx` subtracts rcx from rbx, throws the answer away and keeps only the flags: was it zero, negative, did it overflow. Nearly every arithmetic instruction sets them too.",
                },
                Section {
                    heading: "Jumps",
                    body: "A conditional jump reads the flags: `je` (equal), `jne` (not equal), `jl` / `jle` (less / or equal), `jg` / `jge` (greater / or equal), all for signed numbers. `jmp` always jumps. The target is a label.\n\nAn if-else becomes: compare, jump past the \"then\" part when the condition fails, and end the \"then\" part with a `jmp` past the \"else\".",
                },
            ],
            example: file!("05-branch.s"),
            task: "Exit with the distance between a and b: a - b when a is larger, b - a otherwise. For 12 and 30 that is 18.",
            starter: file!("05-branch.ex.s"),
            solution: file!("05-branch.sol.s"),
            windows: win_lesson(win!("05-branch"), None, None, None),
        },
        Lesson {
            slug: "loops",
            title: "Loops",
            summary: "A counter, a jump back, and walking through bytes.",
            sections: &[
                Section {
                    heading: "A jump backwards",
                    body: "A loop is a conditional jump to an earlier label. Count in a register, `inc` it, `cmp` with the limit, and jump back while it is not reached.",
                },
                Section {
                    heading: "Walking through text",
                    body: "`.asciz` ends a text with a zero byte, as C does, so a program can find the end itself. `movzx eax, byte ptr [rsi + rdx]` loads one byte: `byte ptr` says the size, `[rsi + rdx]` is base address plus index, and `movzx` fills the rest of the register with zeros.\n\nWriting `eax` also clears the upper half of `rax`.",
                },
            ],
            example: file!("06-loops.s"),
            task: "Count the bytes of a zero-terminated text with a loop, then write the text with that count as its length.",
            starter: file!("06-loops.ex.s"),
            solution: file!("06-loops.sol.s"),
            windows: win_lesson(win!("06-loops"), None, None, None),
        },
        Lesson {
            slug: "functions",
            title: "The stack and functions",
            summary: "call, ret, push, pop, and where arguments go.",
            sections: &[
                THE_STACK,
                CALL_RET,
                Section {
                    heading: "The calling convention",
                    body: "On Linux, arguments go in `rdi`, `rsi`, `rdx`, `rcx`, `r8`, `r9` and the result comes back in `rax`. A function may overwrite those (and `r10`, `r11`), but must leave `rbx`, `rbp` and `r12`-`r15` as it found them. A `syscall` overwrites `rcx` and `r11`.",
                },
            ],
            example: file!("07-stack.s"),
            task: "Write the function print, which writes the zero-terminated text whose address is in rdi.",
            starter: file!("07-stack.ex.s"),
            solution: file!("07-stack.sol.s"),
            windows: win_lesson(
                win!("07-stack"),
                None,
                Some(&[
                    THE_STACK,
                    CALL_RET,
                    Section {
                        heading: "The calling convention",
                        body: "On Windows, the first four arguments go in `rcx`, `rdx`, `r8` and `r9`, any more on the stack above the 32 bytes of shadow space, and the result comes back in `rax`. A function may overwrite those and `r10`, `r11`, but must leave `rbx`, `rbp`, `rdi`, `rsi` and `r12`-`r15` as it found them - which is why `print` saves `rbx` before it uses it.\n\nBefore every `call` into Windows, `rsp` must be a multiple of 16 with 32 bytes of room above it. A `call` pushes 8 bytes, so a function starts 8 off: `print` pushes `rbx` (8 more) and then makes 48 bytes of room, which lands on a multiple of 16 again.",
                    },
                ]),
                Some("Write the function print, which writes the zero-terminated text whose address is in rcx."),
            ),
        },
        Lesson {
            slug: "numbers",
            title: "Printing a number",
            summary: "div, remainders, and turning a number into digits.",
            sections: &[
                Section {
                    heading: "Digits from the right",
                    body: "The screen shows characters, not numbers. Dividing by 10 gives the last digit as the remainder; repeat on the quotient until it is 0. The digits come out right to left, so fill a buffer from its end backwards.",
                },
                Section {
                    heading: "div",
                    body: "`div rcx` divides the 128-bit number in `rdx:rax` by rcx: the quotient goes to `rax`, the remainder to `rdx`. Clear `rdx` first (`xor edx, edx`), or it divides a much larger number - or crashes.\n\nAdding `'0'` (48) to a digit 0-9 gives its character. `.bss` with `.skip 32` reserves 32 bytes of zeros that take no room in the program file.",
                },
            ],
            example: file!("08-numbers.s"),
            task: "Add up 1 + 2 + ... + 100 with a loop, then print the sum in decimal with a newline.",
            starter: file!("08-numbers.ex.s"),
            solution: file!("08-numbers.sol.s"),
            windows: win_lesson(win!("08-numbers"), None, None, None),
        },
    ],
};

const REGISTERS: Section = Section {
    heading: "Registers",
    body: "Registers are [[register|the processor's own variables]], 64 bits each: [[rax]], [[rbx]], [[rcx]], [[rdx]], [[rsi]], [[rdi]] and more. `mov rdi, 42` puts the number 42 in [[rdi]]: destination first, then source.",
};

const SECTIONS: Section = Section {
    heading: "Sections",
    body: "`.text` holds the instructions, `.data` the data. `.ascii \"...\"` puts the bytes of a text there, and `\\n` is the newline. A [[label]] such as `msg:` names the address where those bytes start.",
};

const COUNTING: Section = Section {
    heading: "Counting the bytes",
    body: "`.equ len, . - msg` defines a constant: `.` means \"the address here\", right after the text, so the difference is its length. The assembler works that out; nothing runs.\n\nDefine a constant before the line that uses it. In Intel syntax GNU as reads a name it has not seen yet as a memory address, and `mov rdx, len` would then load from address 14 and crash.",
};

const TWO_OPERANDS: Section = Section {
    heading: "Two operands",
    body: "Most x86 instructions take two operands and overwrite the first: `add rbx, 4` means rbx = rbx + 4, `sub rcx, rbx` means rcx = rcx - rbx. The second operand can be a register or a number.",
};

const MULTIPLYING: Section = Section {
    heading: "Multiplying",
    body: "`imul rbx, rbx, 3` multiplies with three operands: rbx = rbx * 3. `imul rax, rdi` is the two-operand form, rax = rax * rdi. The i means signed; for the small numbers here it does not matter.",
};

const THE_STACK: Section = Section {
    heading: "The stack",
    body: "`rsp` points at the top of the stack, memory that grows downwards. `push rax` puts rax on it, `pop rbx` takes the top value off into rbx. It is the place to keep a value while a register is needed for something else.",
};

const CALL_RET: Section = Section {
    heading: "call and ret",
    body: "`call square` pushes the address of the next instruction and jumps to `square`; `ret` pops that address and jumps back. Every push inside a function needs its pop before `ret`, or it returns to the wrong place.",
};

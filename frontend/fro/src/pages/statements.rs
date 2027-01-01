//! Statements: what assembly source is made of, in four levels - kinds of
//! statement, parts of a statement, building blocks, larger units (block up to program). The Assem tile lists
//! the main categories as links; /assem/statements shows all of them with
//! their subcategories; /assem/statements/:category has one category's
//! subcategories in a table, spelled per assembler (or per instruction set
//! architecture, ISA, for instructions and registers, which the ISA decides).
//!
//! Checked 2026-12-25 against the manuals: GNU as (sourceware.org binutils
//! docs), NASM (nasm.us/doc), MASM (learn.microsoft.com), fasm
//! (flatassembler.net manual and Win32 guide), the Windows x64 calling
//! convention, the System V x86-64 psABI and AAPCS64; GNU as operand forms
//! also by assembling them. "-" means the assembler has no such form.
use crate::app::Route;
use crate::components::{RichText, Tile, NOTE_CLASS};
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

const ASSEMBLERS: &[&str] = &["GNU as", "NASM", "MASM", "FASM"];
const ISAS: &[&str] = &["x86-64", "AArch64"];

#[derive(PartialEq)]
pub struct Sub {
    name: &'static str,
    what: &'static str,
    /// One cell per column of the category, RichText (`backticks` = code).
    cells: &'static [&'static str],
}

#[derive(PartialEq)]
pub struct Category {
    slug: &'static str,
    name: &'static str,
    what: &'static str,
    columns: &'static [&'static str],
    subs: &'static [Sub],
}

pub struct Level {
    heading: &'static str,
    categories: &'static [Category],
}

macro_rules! sub {
    ($name:expr, $what:expr, [$($c:expr),* $(,)?]) => {
        Sub { name: $name, what: $what, cells: &[$($c),*] }
    };
}

pub static LEVELS: [Level; 4] = [
    Level {
        heading: "Kinds of statement - what a line is",
        categories: &[
            Category {
                slug: "instruction",
                name: "Instruction",
                what: "One processor step; the assembler turns it into machine code. Which instructions exist is set by the instruction set architecture (ISA), not by the assembler, so this table compares ISAs - every assembler for one ISA has the same ones.",
                columns: ISAS,
                subs: &[
                    sub!("Data movement", "Copy a value between registers and memory.", ["`mov rax, rbx`, `mov rax, [rbx]`", "`mov x0, x1`, `ldr x0, [x1]`"]),
                    sub!("Arithmetic", "Add, subtract, multiply, divide.", ["`add rax, 5`, `imul rax, rbx`", "`add x0, x0, #5`, `mul x0, x0, x1`"]),
                    sub!("Logic and shifts", "Work on the bits of a number.", ["`and`, `or`, `xor`, `shl`", "`and`, `orr`, `eor`, `lsl`"]),
                    sub!("Comparison", "Compare and remember the result in the flags.", ["`cmp rax, 10`", "`cmp x0, #10`"]),
                    sub!("Jumps and branches", "Continue somewhere else, always or on a condition.", ["`jmp`, `je`, `jne`", "`b`, `b.eq`, `b.ne`"]),
                    sub!("Calls and returns", "Jump to a function and come back.", ["`call f`, `ret`", "`bl f`, `ret`"]),
                    sub!("Stack", "Put values on the stack and take them off.", ["`push rax`, `pop rax`", "`stp x29, x30, [sp, #-16]!`, `ldp`"]),
                    sub!("System call", "Ask the operating system for something.", ["`syscall`", "`svc #0`"]),
                ],
            },
            Category {
                slug: "directive",
                name: "Directive",
                what: "An order to the assembler, carried out while it builds the program; mostly no machine code. Every assembler has the same kinds, spelled its own way.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Sections", "Where the following lines go: code, data, zeroed data.", ["`.text`, `.data`, `.bss`", "`section .text`", "`.code`, `.data`; other kinds through `SEGMENT` (`.data?`, `.const`: 32-bit only)", "`section '.text' code`"]),
                    sub!("Data", "Put bytes into the program.", ["`.byte`, `.quad`, `.ascii`", "`db`, `dq`", "`BYTE`, `QWORD` (short: `DB`, `DQ`)", "`db`, `dq`"]),
                    sub!("Reserve space", "Room for data, without contents.", ["`.space 64`", "`resb 64`", "`64 DUP (?)`", "`rb 64`"]),
                    sub!("Repeat", "Write the same line many times.", ["`.rept` … `.endr`", "`times 64 db 0`", "`REPEAT` … `ENDM`", "`times`, `repeat`"]),
                    sub!("Alignment", "Move to an address divisible by a number.", ["`.balign 16`", "`align 16`", "`ALIGN 16`", "`align 16`"]),
                    sub!("Symbols", "Define a symbol or make it visible to the linker.", ["`.equ`, `.globl`", "`equ`, `global`", "`EQU`, `PUBLIC`", "`=`, `public`"]),
                    sub!("Macros", "Define a piece of source to paste in by name.", ["`.macro` … `.endm`", "`%macro` … `%endmacro`", "`MACRO` … `ENDM`", "`macro name { … }`"]),
                    sub!("Conditions", "Assemble lines only when something holds.", ["`.if` … `.endif`", "`%if` … `%endif`", "`IF` … `ENDIF`", "`if` … `end if`"]),
                    sub!("Include", "Read another source file here.", ["`.include \"f.s\"`", "`%include \"f.asm\"`", "`INCLUDE f.inc`", "`include 'f.inc'`"]),
                    sub!("Structures", "Name the fields of a block of data.", ["`.struct` (offsets only)", "`struc` … `endstruc`", "`STRUCT` … `ENDS`", "`struc`"]),
                    sub!("Procedures", "Mark a function, with its own local names.", ["`.func` … `.endfunc` (debug information only)", "- (only in the `%use masm` package)", "[[proc|PROC]] … `ENDP`", "through macros"]),
                    sub!("Syntax and target", "How to read the source, for which ISA (instruction set architecture).", ["`.intel_syntax noprefix`", "`bits 64`", "`ml64` instead of `ml`", "`use64`"]),
                    sub!("Output format", "What kind of file to write.", ["the build chooses", "`-f win64`, `-f elf64`", "always Windows COFF", "`format PE64 console`"]),
                    sub!("Debug info", "Line numbers and stack frames for a debugger.", ["`.file`, `.loc`, `.cfi_…`", "`-g`", "`/Zi`", "-"]),
                ],
            },
            Category {
                slug: "macro-call",
                name: "Macro call",
                what: "A line naming a macro: the assembler replaces it with the macro's lines, its arguments filled in. The call looks the same everywhere; definitions differ.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Definition", "The macro itself, with a name and arguments.", ["`.macro exit code` … `.endm`", "`%macro exit 1` … `%endmacro`", "`exit MACRO code` … `ENDM`", "`macro exit code { … }`"]),
                    sub!("Argument inside", "How the macro's lines refer to an argument.", ["`\\code`", "`%1`", "`code`", "`code`"]),
                    sub!("Call", "Using it: the name and the arguments.", ["`exit 42`", "`exit 42`", "`exit 42`", "`exit 42`"]),
                ],
            },
            Category {
                slug: "empty",
                name: "Empty",
                what: "A line with no instruction, directive or macro call. It still counts: a label alone names the next line's address.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Label only", "Names the address of whatever follows.", ["`loop:`", "`loop:`", "`loop:`", "`loop:`"]),
                    sub!("Comment only", "A note for the reader.", ["`# note`", "`; note`", "`; note`", "`; note`"]),
                    sub!("Blank", "Nothing at all; for readability.", ["", "", "", ""]),
                ],
            },
        ],
    },
    Level {
        heading: "Parts of a statement - what a line is made of",
        categories: &[
            Category {
                slug: "label",
                name: "Label",
                what: "The first part of a line: a name for the address where it stands.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Code label", "Names an instruction, to jump or call to.", ["`start:`", "`start:`", "`start:`", "`start:`"]),
                    sub!("Data label", "Names data. MASM and FASM give it a size from the data.", ["`msg: .ascii \"hi\"`", "`msg: db \"hi\"`", "`msg BYTE \"hi\"`", "`msg db 'hi'`"]),
                    sub!("Local label", "Usable again elsewhere: belongs to the label or procedure above it.", ["`.Lloop:`", "`.loop:`", "`loop:` inside a [[proc|PROC]]", "`.loop:`"]),
                    sub!("Anonymous label", "No name: reached as the nearest one back or forward.", ["`1:` with `1b`, `1f`", "-", "`@@:` with `@B`, `@F`", "`@@:` with `@b`, `@f`"]),
                ],
            },
            Category {
                slug: "mnemonic",
                name: "Mnemonic",
                what: "The second part: the word saying what the line does - an instruction, a directive or a macro.",
                columns: &["Example"],
                subs: &[
                    sub!("Instruction mnemonic", "A short name for a processor operation.", ["`mov`, `add`, `syscall`"]),
                    sub!("Directive name", "An order to the assembler.", ["`.globl` (GNU as), `global` (NASM), `PUBLIC` (MASM)"]),
                    sub!("Macro name", "A macro defined earlier in the source.", ["`exit`"]),
                    sub!("Size suffix", "AT&T syntax adds the operand size to the mnemonic.", ["`movq`, `addl`, `movb`"]),
                    sub!("Prefix", "A word before the mnemonic that changes it (x86).", ["`rep movsb`, `lock add`"]),
                ],
            },
            Category {
                slug: "operands",
                name: "Operands",
                what: "The third part: what the instruction works on. Their number is set by the instruction set architecture (ISA); how they are written is the assembler's.",
                columns: &["GNU as, Intel", "GNU as, AT&T", "NASM", "MASM", "FASM"],
                subs: &[
                    sub!("Register", "A register by name.", ["`rax`", "`%rax`", "`rax`", "`rax`", "`rax`"]),
                    sub!("Immediate", "A number written into the instruction itself.", ["`60`", "`$60`", "`60`", "`60`", "`60`"]),
                    sub!("Memory", "Read or write at an address.", ["`[rbx+8]`", "`8(%rbx)`", "`[rbx+8]`", "`qword ptr [rbx+8]`", "`[rbx+8]`"]),
                    sub!("Symbol as address", "The address a label stands for.", ["`offset msg`", "`$msg`", "`msg`", "`OFFSET msg`", "`msg`"]),
                    sub!("Symbol as contents", "What is stored at that address.", ["`msg`, `[msg]`", "`msg`", "`[msg]`", "`msg`", "`[msg]`"]),
                ],
            },
            Category {
                slug: "comment",
                name: "Comment",
                what: "The last part: text for the reader, ignored by the assembler.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Line comment", "From the sign to the end of the line.", ["`#` (x86), `//` (AArch64), `@` (Arm 32)", "`;`", "`;`", "`;`"]),
                    sub!("Block comment", "Over several lines.", ["`/* … */`", "-", "`COMMENT !` … `!`", "-"]),
                ],
            },
        ],
    },
    Level {
        heading: "Building blocks - what operands are made of",
        categories: &[
            Category {
                slug: "symbols-by-origin",
                name: "Symbols by origin",
                what: "A symbol is a name the assembler gives a number. By where the number comes from:",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Label", "An address in the program.", ["`name:`", "`name:`", "`name:`", "`name:`"]),
                    sub!("Constant", "A plain number, the same wherever the program loads.", ["`.equ len, 14`", "`len equ 14`", "`len EQU 14`", "`len = 14`"]),
                    sub!("Reassignable constant", "A constant that may be set again further down.", ["`.set`, `=`", "`%assign`", "`=`", "`=`"]),
                    sub!("Text substitution", "A name for a piece of text, not a number.", ["none; closest is `.eqv` (or `==`), worked out again wherever it is used", "`%define`", "`TEXTEQU`", "`equ`"]),
                    sub!("Local label", "A label belonging to the one above it.", ["`.Lname:`", "`.name:`", "inside a [[proc|PROC]]", "`.name:`"]),
                    sub!("Anonymous label", "Reached as the nearest one back or forward.", ["`1:`", "-", "`@@:`", "`@@:`"]),
                ],
            },
            Category {
                slug: "symbols-by-binding",
                name: "Symbols by binding",
                what: "Who can see a symbol: only this file, or the linker and other files too.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Local", "Only this file. The default everywhere.", ["", "", "", ""]),
                    sub!("Global", "The linker and other files can see it.", ["`.globl name`", "`global name`", "`PUBLIC name`", "`public name`"]),
                    sub!("External", "Used here, defined in another file.", ["automatic", "`extern name`", "`EXTERN name:`[[proc|PROC]]", "`extrn name`; for a PE the `import` macro of its Windows include files"]),
                    sub!("Weak", "Global, but another definition wins.", ["`.weak name`", "`extern name:weak` (ELF)", "`EXTERN name (fallback):PROC` - the fallback is used when `name` is defined nowhere", "-"]),
                    sub!("Common", "Shared zeroed data that the linker merges.", ["`.comm name, 8`", "`common name 8`", "`COMM name:BYTE:8`", "-"]),
                ],
            },
            Category {
                slug: "symbols-by-type",
                name: "Symbols by type",
                what: "What a symbol names, for the linker and debuggers.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Function", "Code that is called.", ["`.type name, @function`", "`global name:function`", "`name` [[proc|PROC]] … `ENDP`", "through its `proc` macros"]),
                    sub!("Data", "Data, often with its size.", ["`.type name, @object`", "`global name:data`", "the size from `BYTE` …", "the size from `db` …"]),
                ],
            },
            Category {
                slug: "numbers",
                name: "Numbers",
                what: "Numbers written in the source, in different bases.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Decimal", "Base 10.", ["`42`", "`42`", "`42`", "`42`"]),
                    sub!("Hexadecimal", "Base 16. MASM needs a leading digit: `0FFh`.", ["`0x2a`", "`0x2a`, `2ah`", "`2Ah`", "`0x2a`, `2ah`, `$2a`"]),
                    sub!("Binary", "Base 2. MASM's manual gives the suffix `y`, since `b` is also a hexadecimal digit.", ["`0b101010`", "`0b101010`, `101010b`", "`101010y`", "`101010b`"]),
                    sub!("Octal", "Base 8.", ["`052`", "`52o`, `52q`", "`52o`, `52q`", "`52o`"]),
                    sub!("Character", "The code of a character.", ["`'A`", "`'A'`", "`'A'`", "`'A'`"]),
                ],
            },
            Category {
                slug: "registers",
                name: "Registers",
                what: "The processor's own storage places. Which exist is set by the instruction set architecture (ISA), so this table compares ISAs.",
                columns: ISAS,
                subs: &[
                    sub!("General", "For any value.", ["`rax` … `r15` (16)", "`x0` … `x30` (31)"]),
                    sub!("Part of a register", "The lower bits under another name.", ["`eax`, `ax`, `al`", "`w0`"]),
                    sub!("Stack pointer", "The top of the stack.", ["`rsp`", "`sp`"]),
                    sub!("Frame pointer", "The current function's place on the stack.", ["`rbp`", "`x29`"]),
                    sub!("Return address", "Where a function goes back to.", ["on the stack", "`x30` (`lr`)"]),
                    sub!("Program counter", "The address of the current instruction.", ["`rip`", "`pc`"]),
                    sub!("Flags", "Results of the last comparison.", ["`rflags`", "`nzcv`"]),
                    sub!("Zero register", "Always reads as 0.", ["-", "`xzr`"]),
                    sub!("Floating point and vector", "For fractions and many values at once.", ["`xmm0` …", "`v0` …, `d0` …"]),
                ],
            },
            Category {
                slug: "expressions",
                name: "Expressions",
                what: "Calculations the assembler does while building; the result is a number in the program.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Current address", "Where the assembler is now.", ["`.`", "`$`", "`$`", "`$`"]),
                    sub!("Length", "Here minus a label: the size of what is between.", ["`. - msg`", "`$ - msg`", "`$ - msg`", "`$ - msg`"]),
                    sub!("Arithmetic", "Numbers and symbols combined.", ["`4*8 + len`", "`4*8 + len`", "`4*8 + len`", "`4*8 + len`"]),
                    sub!("Bit operations", "Shift and mask.", ["`1 << 4`", "`1 << 4`", "`1 SHL 4`", "`1 shl 4`"]),
                ],
            },
        ],
    },
    Level {
        heading: "Larger units - what statements make up",
        categories: &[
            Category {
                slug: "block",
                name: "Block",
                what: "A run of statements with a label at its start: a loop body, the branches of an if. Assembly has no block syntax - a label and a jump make one, so the jumps come from the instruction set architecture (ISA) and this table compares ISAs.",
                columns: ISAS,
                subs: &[
                    sub!("Loop", "Repeat the block while a condition holds: count down and jump back.", ["`top:` … `dec rcx`, `jnz top`", "`top:` … `subs x0, x0, #1`, `b.ne top`"]),
                    sub!("If", "Skip the block unless the condition holds: jump over it on the opposite condition.", ["`cmp rax, 0`, `je skip` … `skip:`", "`cbz x0, skip` … `skip:`"]),
                    sub!("If-else", "Two blocks, one of which runs.", ["`jne other` … `jmp done`, `other:` … `done:`", "`b.ne other` … `b done`, `other:` … `done:`"]),
                    sub!("Jump table", "Pick one of many blocks by number: a table of their addresses.", ["`jmp [table + rax*8]`", "`ldr x1, [x2, x0, lsl #3]`, `br x1`"]),
                    sub!("Structured shortcuts", "Some assemblers write the labels and jumps for you.", ["MASM: `.IF` … `.ENDIF`, `.WHILE` … `.ENDW`, 32-bit `ml` only - not in `ml64`; FASM: `.if` macros in its extended Windows include files (`win64ax.inc`)", "-"]),
                ],
            },
            Category {
                slug: "functions",
                name: "Functions",
                what: "A piece of code that is called and comes back to where it was called from, so one piece serves many places. The instruction set architecture (ISA) gives only the call and return instructions; the rest - where arguments and the result go, which registers a function must leave as it found them - is an agreement, the calling convention, which differs per ISA and per system. Hence the columns: x86-64 on Linux, x86-64 on Windows, AArch64 on Linux. A function written by these rules works with any other code that keeps them, C included.",
                columns: &["x86-64, Linux", "x86-64, Windows", "AArch64, Linux"],
                subs: &[
                    sub!("Definition", "A label at its first instruction is all it takes; MASM can also mark it.", ["a label: `f:`", "a label, or `f` [[proc|PROC]] … `f ENDP` (MASM)", "a label: `f:`"]),
                    sub!("Call", "Remember where to come back to, and jump to the function.", ["`call f`", "`call f`", "`bl f`"]),
                    sub!("Return", "Jump back to the remembered address.", ["`ret`", "`ret`", "`ret`"]),
                    sub!("Return address", "Where the address to come back to is kept. In a register, a function that calls another must save it first.", ["on the stack, pushed by `call`", "on the stack, pushed by `call`", "`x30` (`lr`)"]),
                    sub!("Arguments", "Where the caller puts the values the function works on, first one first; more go on the stack.", ["`rdi`, `rsi`, `rdx`, `rcx`, `r8`, `r9`", "`rcx`, `rdx`, `r8`, `r9`", "`x0` … `x7`"]),
                    sub!("Result", "Where the function leaves its answer.", ["`rax`", "`rax`", "`x0`"]),
                    sub!("May overwrite", "Registers a function may change freely; a caller that needs their value saves it itself (caller-saved).", ["`rax`, `rcx`, `rdx`, `rsi`, `rdi`, `r8` … `r11`, all `xmm`", "`rax`, `rcx`, `rdx`, `r8` … `r11`, `xmm0` … `xmm5`", "`x0` … `x17` (`x18` is the platform's: leave it alone)"]),
                    sub!("Must keep", "Registers a function must put back as it found them before `ret` (callee-saved).", ["`rbx`, `rbp`, `r12` … `r15`, `rsp`", "`rbx`, `rbp`, `rsi`, `rdi`, `r12` … `r15`, `rsp`, `xmm6` … `xmm15`", "`x19` … `x29`, `sp`, and the lower halves of `v8` … `v15`"]),
                    sub!("Stack alignment", "The stack pointer must be a multiple of 16 at a call; a misaligned one can crash a library function.", ["`rsp` a multiple of 16 just before `call`", "`rsp` a multiple of 16 just before `call`", "`sp` a multiple of 16 whenever memory is reached through it, and at every call"]),
                    sub!("Shadow space", "Room the caller reserves on the stack for the function to store its register arguments in.", ["-", "32 bytes, reserved by the caller even for fewer than four arguments", "-"]),
                    sub!("Red zone", "Stack below the stack pointer that a function calling no other may use without moving it.", ["128 bytes", "-", "-"]),
                    sub!("Prologue", "The first lines: save what must be kept and, if wanted, set up a frame pointer - it is optional everywhere.", ["`push rbp`, `mov rbp, rsp`", "`push rbp`, `mov rbp, rsp`, or only `sub rsp, N`", "`stp x29, x30, [sp, #-16]!`, `mov x29, sp`"]),
                    sub!("Local variables", "Room on the stack for the function's own values, given back before it returns.", ["`sub rsp, 16`, then `[rbp-8]`", "`sub rsp, 16`, then `[rbp-8]`", "`sub sp, sp, #16`, then `[sp]`"]),
                    sub!("Epilogue", "The last lines: undo the prologue and return.", ["`leave`, `ret`", "`lea rsp, [rbp]`, `pop rbp`, `ret` - not `leave`: Windows allows only `add rsp`/`lea rsp`, pops and `ret` here, so it can unwind the stack after a crash", "`ldp x29, x30, [sp], #16`, `ret`"]),
                ],
            },
            Category {
                slug: "macro-definition",
                name: "Macro definition",
                what: "A named block of statements that the assembler pastes in wherever the name is used, its arguments filled in. Unlike a function it costs no call: every use is a fresh copy.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Start and end", "The name, the arguments, the lines, the end.", ["`.macro m a, b` … `.endm`", "`%macro m 2` … `%endmacro`", "`m MACRO a, b` … `ENDM`", "`macro m a, b { … }`"]),
                    sub!("Using an argument", "How a line inside refers to an argument.", ["`\\a`", "`%1`, `%2`", "`a`", "`a`"]),
                    sub!("Default value", "An argument that may be left out.", ["`.macro m a=1`", "`%macro m 0-1 1`", "`a:=<1>`", "`macro m a=1`"]),
                    sub!("Any number of arguments", "The last argument takes all the rest.", ["`a:vararg`", "`%macro m 1-*`", "`a:VARARG`", "`macro m [a] { … }`"]),
                    sub!("Unique labels", "A label inside gets a new name at every use, so two uses do not clash.", ["`\\@` in the label's name", "`%%top:`", "`LOCAL top`", "`local top`"]),
                    sub!("Repeat per item", "The same lines once for each item of a list.", ["`.irp r, rax, rbx` … `.endr`", "`%rep` … `%endrep` with `%rotate`", "`FOR r, <rax, rbx>` … `ENDM`", "`irp r, rax, rbx { … }`"]),
                    sub!("Leave early", "Stop pasting the rest of the macro.", ["`.exitm`", "`%exitmacro`", "`EXITM`", "- (put the rest inside `if` … `end if`)"]),
                ],
            },
            Category {
                slug: "data-block",
                name: "Data block",
                what: "A label followed by data directives: a string, a table, an array. The label names the first byte; the program finds the rest by counting from it.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("String", "Characters, one byte each; 10 is a new line.", ["`.ascii \"hi\\n\"`", "`db \"hi\", 10`", "`BYTE \"hi\", 10`", "`db 'hi', 10`"]),
                    sub!("Zero-terminated string", "Ends with a 0 byte, so code can find its end, as C does.", ["`.asciz \"hi\"`", "`db \"hi\", 0`", "`BYTE \"hi\", 0`", "`db 'hi', 0`"]),
                    sub!("Length", "Counted by the assembler: here minus the label.", ["`len = . - msg`", "`len equ $ - msg`", "`len EQU $ - msg`", "`len = $ - msg`"]),
                    sub!("Array", "Numbers of one size in a row.", ["`.quad 1, 2, 3`", "`dq 1, 2, 3`", "`QWORD 1, 2, 3`", "`dq 1, 2, 3`"]),
                    sub!("Table of addresses", "Labels as data, for a jump table or a list of strings.", ["`.quad a, b`", "`dq a, b`", "`QWORD a, b`", "`dq a, b`"]),
                    sub!("Zeroed buffer", "Room only, filled with zeros when the program starts.", ["`.space 64` after `.bss`", "`resb 64` after `section .bss`", "`BYTE 64 DUP (?)`", "`db 64 dup (0)` (`rb 64` leaves it undefined)"]),
                    sub!("Structure", "A layout of named fields, then data in that layout.", ["`.struct` (offsets only)", "`struc p` … `endstruc`, then `istruc p` … `iend`, fields with `at`", "`p STRUCT` … `p ENDS`, then `p <>`", "`struc p { … }`, then `x p`"]),
                ],
            },
            Category {
                slug: "section",
                name: "Section",
                what: "All code, or all data of one kind, together. The linker gathers each section from every file into one, and the system gives each its rights: code may run but not be written, data may be written but not run. In the program they are named .text, .data, .bss and .rodata on Linux (ELF), .rdata for read-only data on Windows (PE).",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Code", "Instructions; runnable, not writable.", ["`.text`", "`section .text`", "`.code`", "`section '.text' code readable executable`"]),
                    sub!("Data", "Data with contents; writable.", ["`.data`", "`section .data`", "`.data`", "`section '.data' data readable writeable`"]),
                    sub!("Read-only data", "Constants and strings; a write to them crashes the program.", ["`.section .rodata`", "`section .rodata` (Windows: `.rdata`)", "`name SEGMENT READ` … `name ENDS` (`.const` is 32-bit only)", "`section '.rdata' data readable`"]),
                    sub!("Zeroed data", "Room only: takes no space in the file, zeros at the start.", ["`.bss`", "`section .bss`", "a `SEGMENT` holding only `?` data (`.data?` is 32-bit only)", "`section '.bss' data readable writeable`"]),
                    sub!("A section of your own", "Any name, with the rights you give it.", ["`.section .mine, \"aw\"`", "`section .mine`", "`mine SEGMENT` … `mine ENDS`", "`section '.mine' data readable`"]),
                ],
            },
            Category {
                slug: "source-file",
                name: "Source file and object file",
                what: "One source file is one unit for the assembler: it becomes one object file - machine code with names still open. Global and external symbols connect it to other files; the linker joins them into a program or library.",
                columns: ASSEMBLERS,
                subs: &[
                    sub!("Source file", "The text you write.", ["`.s` (`.S`: through the C preprocessor first)", "`.asm`", "`.asm`", "`.asm`"]),
                    sub!("Assemble", "Turn it into an object file.", ["`as f.s -o f.o`", "`nasm -f elf64 f.asm` (Windows: `-f win64`)", "`ml64 /c f.asm`", "`fasm f.asm`"]),
                    sub!("Object file", "What comes out.", ["`.o` (ELF on Linux, COFF on Windows)", "`.o` (Linux), `.obj` (Windows)", "`.obj` (COFF)", "`.o`/`.obj` with `format ELF64` or `format MS64 COFF`; or a program directly"]),
                    sub!("Export", "Offer a symbol to other files.", ["`.globl name`", "`global name`", "`PUBLIC name`", "`public name`"]),
                    sub!("Import", "Use a symbol from another file.", ["automatic for an unknown name", "`extern name`", "`EXTERN name:PROC`", "`extrn name`"]),
                    sub!("End of file", "A line that ends the source.", ["-", "-", "`END`", "-"]),
                ],
            },
            Category {
                slug: "library",
                name: "Library",
                what: "Object files bundled for other programs to use. Static: copied into the program when it is linked. Shared: one file on the system, loaded when the program starts. This differs per system, not per assembler.",
                columns: &["Linux", "Windows"],
                subs: &[
                    sub!("Static library", "A bundle of object files.", ["`libx.a`, made by `ar rcs libx.a f.o`", "`x.lib`, made by `lib /OUT:x.lib f.obj`"]),
                    sub!("Shared library", "A file loaded at run time.", ["`libx.so`, made by `ld -shared`", "`x.dll`, made by `link /DLL`"]),
                    sub!("Linking a static one", "Its code is copied in.", ["`ld main.o libx.a`", "`link main.obj x.lib`"]),
                    sub!("Linking a shared one", "The program only notes the name; it is found at start.", ["`ld main.o -lx`, plus `--dynamic-linker` (the loader that finds it)", "`link main.obj x.lib`, where `x.lib` is an import library naming the DLL"]),
                    sub!("Where it is found at run time", "The folders searched when the program starts.", ["`LD_LIBRARY_PATH`, the folders stored in the program (`RUNPATH`), `/etc/ld.so.cache`, then `/lib`, `/usr/lib`; NixOS relies on the stored folders", "the known system DLLs, then the program's folder, the system folders, the current folder, `PATH`"]),
                    sub!("The system's own", "The library between a program and the system.", ["libc (`libc.so.6`) - optional: a program can make system calls itself, as the courses here do", "`kernel32.dll` (and `ntdll.dll`) - required: Windows has no fixed system call numbers"]),
                ],
            },
            Category {
                slug: "program",
                name: "Program",
                what: "What the linker writes from the object files and libraries: a file the system can load and run. The largest unit.",
                columns: &["Linux", "Windows"],
                subs: &[
                    sub!("File format", "How the file is laid out.", ["ELF, no extension", "PE, `.exe`"]),
                    sub!("Link", "Object files in, program out.", ["`ld f.o -o f`", "`link f.obj /SUBSYSTEM:CONSOLE /ENTRY:main kernel32.lib`; with MSYS2, `ld` or `gcc`"]),
                    sub!("Entry point", "The first instruction to run.", ["`_start` (another with `ld -e`)", "any name, given by `/ENTRY` (MASM) or `entry` (FASM)"]),
                    sub!("Arguments", "What was typed after the program's name.", ["on the stack at the start: the count at `rsp`, then their addresses, a 0, then the environment", "`GetCommandLineW` from `kernel32.dll`"]),
                    sub!("Ending", "How the program stops.", ["the exit system call", "calling `ExitProcess`"]),
                    sub!("Exit code", "The number it hands back.", ["0-255", "32 bits"]),
                    sub!("Run", "Start it from a shell.", ["`./f`", "`f.exe`, or `f`"]),
                ],
            },
        ],
    },
];

/// URL part of a subcategory: its name in lower case, every run of other
/// characters a single `-` (unique within a category).
fn sub_slug(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

fn category(slug: &str) -> Option<&'static Category> {
    LEVELS
        .iter()
        .flat_map(|l| l.categories.iter())
        .find(|c| c.slug == slug)
}

const INFO: &str = "What assembly source is made of, in every assembler (GNU as, NASM, MASM, FASM): a program is a series of statements, one per line.\n\nA statement is an instruction, a directive, a macro call or empty. It is made of up to four parts - label, mnemonic, operands, comment - its operands are built from symbols, numbers, registers and expressions, and statements make up larger units: blocks, functions, macros, data blocks, sections, files, libraries and the program. Each name opens its subcategories.";

/// On the Assem page: title, info and summary; the categories are on the
/// page its title opens.
#[component]
pub fn StatementsTile() -> Element {
    rsx! {
        Tile { title: "Statements", info: INFO, to: Route::StatementsPage {},
            p { class: NOTE_CLASS, "What assembly source is made of: kinds of statement, their parts, the building blocks, and the larger units they make up." }
        }
    }
}

#[component]
fn CategoryLink(c: &'static Category) -> Element {
    rsx! {
        Link {
            class: "link link-primary link-hover",
            to: Route::StatementPage { category: c.slug.to_string() },
            "{c.name}"
        }
    }
}

#[component]
fn SubLink(c: &'static Category, s: &'static Sub) -> Element {
    rsx! {
        Link {
            class: "link link-primary link-hover",
            title: "{s.what}",
            to: Route::StatementSubPage { category: c.slug.to_string(), sub: sub_slug(s.name) },
            "{s.name}"
        }
    }
}

fn crumbs(last: Option<&'static str>) -> Element {
    rsx! {
        div { class: "text-sm",
            Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
            " / "
            match last {
                Some(name) => rsx! {
                    Link { class: "link link-primary link-hover", to: Route::StatementsPage {}, "Statements" }
                    " / {name}"
                },
                None => rsx! { "Statements" },
            }
        }
    }
}

/// /assem/statements: every main category with its subcategories.
#[component]
pub fn StatementsPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            {crumbs(None)}
            h1 { class: "text-2xl font-semibold", "Statements" }
            p { class: "text-sm",
                Link {
                    class: "link link-primary link-hover",
                    to: Route::StatementDiffsPage {},
                    "Diffs between assemblers"
                }
                span { class: "text-base-content/70",
                    " - where GNU as, NASM, MASM and FASM spell the same statement differently"
                }
            }
            RichText { text: INFO }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for level in LEVELS.iter() {
                    section { key: "{level.heading}", class: "mb-4 break-inside-avoid",
                        h2 { class: "mb-1 text-lg font-semibold", "{level.heading}" }
                        ul { class: "list-disc space-y-1 pl-5 text-sm leading-relaxed",
                            for c in level.categories {
                                li { key: "{c.slug}",
                                    CategoryLink { c }
                                    span { class: "text-base-content/80", ": " }
                                    for (i , sub) in c.subs.iter().enumerate() {
                                        span { key: "{i}",
                                            if i > 0 {
                                                span { class: "text-base-content/80", ", " }
                                            }
                                            SubLink { c, s: sub }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Whether a category compares assemblers: every column names one (the
/// Operands table splits GNU as into its Intel and AT&T syntax).
fn compares_assemblers(c: &Category) -> bool {
    c.columns.len() > 1
        && c.columns
            .iter()
            .all(|col| ASSEMBLERS.iter().any(|a| col.starts_with(a)))
}

/// /assem/statements/diffs: per category that compares assemblers, one
/// assembler picked as the base and the others shown only where they
/// spell a subcategory differently.
#[component]
pub fn StatementDiffsPage() -> Element {
    let mut base = use_signal(|| ASSEMBLERS[0]);
    let others: Vec<&'static Category> = LEVELS
        .iter()
        .flat_map(|l| l.categories.iter())
        .filter(|c| !compares_assemblers(c))
        .collect();
    rsx! {
        div { class: "flex flex-col gap-4",
            {crumbs(Some("Diffs between assemblers"))}
            h1 { class: "text-2xl font-semibold", "Diffs between assemblers" }
            p { class: "text-sm leading-relaxed text-base-content/70",
                "Pick one assembler as the base: every table then shows its spelling, and for the others only where they differ from it - \"same\" where they agree. \"-\" means the assembler has no such form."
            }
            div { class: "flex flex-wrap gap-2",
                for a in ASSEMBLERS.iter().copied() {
                    button {
                        key: "{a}",
                        class: if base() == a { "btn btn-sm btn-neutral" } else { "btn btn-sm" },
                        onclick: move |_| base.set(a),
                        "{a}"
                    }
                }
            }
            for level in LEVELS.iter() {
                for c in level.categories.iter().filter(|c| compares_assemblers(c)) {
                    DiffTable { key: "{c.slug}", c, base: base() }
                }
            }
            section { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-semibold", "Not compared here" }
                p { class: "text-sm leading-relaxed text-base-content/70",
                    "These tables compare something other than assemblers: instructions, registers and blocks are set by the processor family (ISA), so every assembler for one ISA has the same ones; the others compare systems or show examples."
                }
                ul { class: "list-disc pl-5 text-sm leading-relaxed",
                    for c in others {
                        li { key: "{c.slug}", CategoryLink { c } }
                    }
                }
            }
        }
    }
}

/// One category's table on the diffs page.
#[component]
fn DiffTable(c: &'static Category, base: &'static str) -> Element {
    let bi = c
        .columns
        .iter()
        .position(|col| col.starts_with(base))
        .unwrap_or(0);
    let rest: Vec<usize> = (0..c.columns.len()).filter(|&i| i != bi).collect();
    let differ = c
        .subs
        .iter()
        .filter(|s| s.cells.iter().any(|cell| *cell != s.cells[bi]))
        .count();
    rsx! {
        section { class: "flex flex-col gap-1",
            h2 { class: "text-lg font-semibold", CategoryLink { c } }
            p { class: "text-sm text-base-content/70", "{differ} of {c.subs.len()} subcategories differ." }
            div { class: "overflow-x-auto",
                table { class: "table table-sm",
                    thead {
                        tr {
                            th { class: "text-sm", "Subcategory" }
                            th { class: "text-sm", "{c.columns[bi]}" }
                            for &i in rest.iter() {
                                th { key: "{i}", class: "text-sm", "{c.columns[i]}" }
                            }
                        }
                    }
                    tbody {
                        for s in c.subs {
                            tr { key: "{s.name}",
                                td { class: "text-sm font-semibold", SubLink { c, s } }
                                td { RichText { text: s.cells[bi] } }
                                for &i in rest.iter() {
                                    td { key: "{i}",
                                        if s.cells[i] == s.cells[bi] {
                                            span { class: "text-sm text-base-content/50", "same" }
                                        } else {
                                            RichText { text: s.cells[i] }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// /assem/statements/:category: its subcategories, one row each.
#[component]
pub fn StatementPage(category: String) -> Element {
    let Some(c) = self::category(&category) else {
        return rsx! { PageNotFound { segments: vec!["assem".into(), "statements".into(), category] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            {crumbs(Some(c.name))}
            h1 { class: "text-2xl font-semibold", "{c.name}" }
            RichText { text: c.what }
            div { class: "overflow-x-auto",
                table { class: "table table-sm",
                    thead {
                        tr {
                            th { class: "text-sm", "Subcategory" }
                            th { class: "text-sm", "What it is" }
                            for col in c.columns {
                                th { key: "{col}", class: "text-sm", "{col}" }
                            }
                        }
                    }
                    tbody {
                        for s in c.subs {
                            tr { key: "{s.name}",
                                td { class: "text-sm font-semibold", SubLink { c, s } }
                                td { class: "text-sm", "{s.what}" }
                                for (i , cell) in s.cells.iter().enumerate() {
                                    td { key: "{i}", RichText { text: *cell } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// /assem/statements/:category/:sub: one subcategory, spelled in each of
/// the category's columns (assembler, ISA or system).
#[component]
pub fn StatementSubPage(category: String, sub: String) -> Element {
    let found = self::category(&category).and_then(|c| {
        c.subs
            .iter()
            .find(|s| sub_slug(s.name) == sub)
            .map(|s| (c, s))
    });
    let Some((c, s)) = found else {
        return rsx! { PageNotFound { segments: vec!["assem".into(), "statements".into(), category, sub] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / "
                Link { class: "link link-primary link-hover", to: Route::StatementsPage {}, "Statements" }
                " / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::StatementPage { category: c.slug.to_string() },
                    "{c.name}"
                }
                " / {s.name}"
            }
            h1 { class: "text-2xl font-semibold", "{s.name}" }
            p { class: NOTE_CLASS, "{s.what} A subcategory of {c.name}: {c.what}" }
            div { class: "grid gap-4 md:grid-cols-2 xl:grid-cols-4",
                for (col , cell) in c.columns.iter().zip(s.cells.iter()) {
                    section { key: "{col}", class: "rounded-box border border-base-300 p-4",
                        h2 { class: "mb-2 text-lg font-semibold", "{col}" }
                        RichText { text: *cell }
                    }
                }
            }
        }
    }
}

/// One assembler's spelling of every category that compares assemblers,
/// level by level: a table per level with category, subcategory and this
/// assembler's cell (both cells where it has two columns, as GNU as has
/// for Intel and AT&T operands). The GAS statements page uses it.
#[component]
pub fn AssemblerStatementTables(assembler: &'static str) -> Element {
    rsx! {
        for level in LEVELS.iter() {
            if level.categories.iter().any(compares_assemblers) {
                section { key: "{level.heading}", class: "flex flex-col gap-2",
                    h2 { class: "text-lg font-semibold", "{level.heading}" }
                    div { class: "overflow-x-auto",
                        table { class: "table table-sm",
                            thead {
                                tr {
                                    th { class: "text-sm", "Category" }
                                    th { class: "text-sm", "Subcategory" }
                                    th { class: "text-sm", "What it is" }
                                    th { class: "text-sm", "{assembler}" }
                                }
                            }
                            tbody {
                                for c in level.categories.iter().filter(|c| compares_assemblers(c)) {
                                    for (i , s) in c.subs.iter().enumerate() {
                                        tr { key: "{c.slug}-{s.name}",
                                            td { class: "align-top text-sm font-semibold",
                                                if i == 0 {
                                                    CategoryLink { c }
                                                }
                                            }
                                            td { class: "align-top text-sm", SubLink { c, s } }
                                            td { class: "align-top text-sm", "{s.what}" }
                                            td { class: "align-top",
                                                for (col , cell) in c.columns.iter().zip(s.cells.iter()).filter(|(col, _)| col.starts_with(assembler)) {
                                                    div { key: "{col}",
                                                        if *col != assembler {
                                                            span { class: "text-xs text-base-content/70",
                                                                "{col.trim_start_matches(assembler).trim_start_matches(\", \")}: "
                                                            }
                                                        }
                                                        RichText { text: *cell }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

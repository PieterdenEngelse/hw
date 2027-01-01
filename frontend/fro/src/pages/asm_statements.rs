//! The Statements tile on each assembler's page (/assem/assemblers/:name)
//! and the page it opens, /assem/assemblers/:name/statements: that
//! assembler's own rules for a statement, then every statement category
//! spelled its way (its column of pages/statements.rs).
//!
//! Checked 2026-12-31. GNU as 2.46: by assembling every rule's example for
//! x86-64, AArch64 and ARMv7. NASM 3.02: the same. MASM (ml64), which cannot
//! run here: against learn.microsoft.com (directive pages and the MASM BNF
//! grammar); not found there and kept from knowledge: `\` line
//! continuation, `:` local to a PROC vs `::`, ml64 data references being
//! RIP-relative.
use crate::app::Route;
use crate::components::{RichText, Tile, NOTE_CLASS};
use crate::pages::statements::AssemblerStatementTables;
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

struct AsmStatements {
    /// The assembler's slug in pages/assemblers.rs.
    slug: &'static str,
    /// As in the breadcrumb: the assembler page's title.
    title: &'static str,
    /// Its column name in pages/statements.rs.
    column: &'static str,
    summary: &'static str,
    info: &'static str,
    /// RichText, paragraphs (blank lines) in newspaper columns.
    rules: &'static str,
}

static ALL: [AsmStatements; 3] = [
    AsmStatements {
        slug: "gas",
        title: "GAS",
        column: "GNU as",
        summary: "How GNU as reads a statement - lines, labels, names, numbers, directives, comments per ISA - and every kind of statement spelled its way.",
        info: "GNU as's own rules for a statement: where one ends, how labels, symbols, numbers and strings are written, what its directives look like, and which comment sign each ISA uses - with its traps, such as `.word` and `.align` meaning different sizes per ISA.\n\nBelow the rules, every statement category from the Statements page, with only the GNU as spelling.",
        rules: r#"A statement ends at the end of the line, or at the statement separator, which on x86, AArch64 and 32-bit ARM is `;`: `mov x0, 1; mov x1, 2` is two statements. A line ending in `\` does not continue on the next; each line stands alone.

Its parts, all optional, in this order: one or more labels, each ending in `:`; a mnemonic - an instruction, a directive or a macro name; the operands, separated by commas; a comment. Spaces at the start of a line mean nothing, so a label need not stand in the first column and an instruction need not be indented.

Symbol names are made of letters, digits, `_`, `.` and `$`, and do not start with a digit. Case counts: `Loop` and `loop` are two names. A name starting with `.L` is local to the file and left out of the object file's symbol table, which is how compilers name their jump targets.

Local labels are a number and a colon, `1:`, used again as often as needed; `1b` means the nearest `1:` back, `1f` the nearest one forward. `.` is the current address: `len = . - msg` is the length of what lies between `msg` and here.

`name = value` gives a symbol a value and may be repeated further down, the same as `.set name, value`; `.equ` does the same, and `.equiv` refuses a name that already has one.

Numbers: `42` decimal, `0x2a` hexadecimal, `0b101010` binary, and a leading zero means octal - `010` is 8, not 10. `'A` (one quote) is the character's code, 65. Strings stand in double quotes with C's escapes: `\n`, `\t`, `\"`, `\\`, `\012`. `.ascii` writes the bytes only; `.asciz` and `.string` add a 0 byte at the end.

Every directive starts with a dot. Data sizes: `.byte` 1 byte, `.short` (or `.hword`) 2, `.long` (or `.int`) 4, `.quad` 8. `.word` depends on the ISA: 2 bytes on x86, 4 on AArch64 and 32-bit ARM - the same line gives different data.

Alignment has the same trap: `.align 4` means 4 bytes on x86 but 2 to the power 4, 16 bytes, on AArch64 and ARM. `.balign 16` (bytes) and `.p2align 4` (power of two) mean the same on every ISA, so they are the safe choice.

Sections: `.text`, `.data` and `.bss` switch to the usual three; any other with `.section name, "flags", @type`, such as `.section .rodata`. On 32-bit ARM the type must be written `%progbits`, since `@` starts a comment there; `%progbits` works on every ISA, so it is the safe spelling.

Comments: `#` to the end of the line on x86, `//` on AArch64, `@` on 32-bit ARM, and `/* ... */` over several lines everywhere. A `#` as the first character of a line is a comment on every ISA.

Macros: `.macro name a, b=1` ... `.endm`; inside, `\a` is the argument and `\@` a number that changes at every use, for labels that must not clash. `.rept 3` ... `.endr` repeats lines, `.irp r, x0, x1` ... `.endr` repeats them once per item. Conditions: `.if`, `.ifdef`, `.else`, `.endif`. `.include "file"` reads another source file; `.incbin "file"` copies a file's bytes in.

GNU as itself has no `#include` or `#define`: a file named `.S` (capital S) passed to `gcc` goes through the C preprocessor first, a `.s` file does not. On x86, `.intel_syntax noprefix` switches to Intel syntax and `.att_syntax` back to the default AT&T."#,
    },
    AsmStatements {
        slug: "nasm",
        title: "NASM",
        column: "NASM",
        summary: "How NASM reads a statement - one per line, labels, local `.names`, numbers, three kinds of quotes, `[ ]` memory, `%` macros - and every kind of statement spelled its way.",
        info: "NASM's own rules for a statement: one per line, labels with or without a colon, local labels starting with a dot, numbers in many notations, strings in three kinds of quotes, memory always in square brackets, and its `%` preprocessor - with its traps, such as `default rel` in 64-bit code.\n\nBelow the rules, every statement category from the Statements page, with only the NASM spelling.",
        rules: r#"One statement per line: NASM has no statement separator, since `;` starts a comment. A line ending in `\` continues on the next. Its parts, all optional, in this order: a label, an instruction or directive with its operands, a comment.

The colon after a label may be left out, but then a label that looks like an instruction (a typo such as `lodab`) is taken as a label; with the colon there is no doubt, and NASM warns about a label alone on a line without one.

Names are made of letters, digits and `_ $ # @ ~ . ?`; the manual lets them start only with a letter, `.`, `_` or `?` (NASM 3 also takes `@`). Labels are case-sensitive; instructions, registers and directives are not (`MOV` and `mov` are the same). A `$` before a name makes it a name even when it is spelled like a register: `$rax` is a label.

A label starting with a dot is local: it belongs to the last label without a dot before it, so `.loop` after `print:` is really `print.loop`, and every function can have its own `.loop`. `$` is the address of the current line, `$$` the start of the current section: `len equ $ - msg`.

`equ` gives a name a constant value, once. `%assign` sets a number that may change further down; `%define` names a piece of text, substituted before assembly.

Numbers: `42` decimal - a leading zero does not mean octal, `010` is 10. Hexadecimal `0x2a` or `2ah` (a leading digit needed: `0ffh`); binary `0b101010` or `101010b`; octal `0o52` or `52q`. Underscores may separate digits: `0x_ffff_0000`.

Strings stand in single quotes, double quotes or backquotes. Only a string in backquotes understands escapes such as `\n`; in `'...'` and `"..."` a backslash is just a backslash, so a new line is written as the byte 10: `db 'hi', 10`. A character constant such as `'ab'` is a number, its bytes stored in order (little-endian).

Data: `db` 1 byte, `dw` 2, `dd` 4, `dq` 8, `dt` 10; room without contents: `resb`, `resw`, `resd`, `resq`, used in `section .bss`. `times 64 db 0` repeats a line.

Memory is always in square brackets: `msg` is the address, `[msg]` what is stored there. A size, where the operands do not give one, is a bare word: `mov dword [rbx], 1`, `byte`, `word`, `qword` - no `ptr`. In 64-bit code `[msg]` is an absolute address unless `default rel` stands at the top (or `[rel msg]` in the operand), which makes it relative to the instruction, as position-independent programs need. NASM 3 warns when neither `default rel` nor `default abs` is written.

Directives without a dot: `bits 64`, `section .text`, `section .data`, `section .bss`, `section .rodata`; `global _start`, `extern printf`; `align 16` (bytes; in code it pads with `nop`); `incbin "file"` copies a file's bytes in. `org` exists only for `-f bin`.

Comments: `;` to the end of the line, and nothing else. A block is commented out with `%if 0` ... `%endif`.

The preprocessor works on lines starting with `%`: `%include "file"`; `%macro name 2` ... `%endmacro`, where `%1` and `%2` are the arguments and `%%label` gives a label a new name at every use; `%rep 4` ... `%endrep`; `%if`, `%ifdef`, `%else`, `%endif`; `%error` to stop with a message. `struc` ... `endstruc` names the fields of a structure, `istruc` ... `iend` fills one in."#,
    },
    AsmStatements {
        slug: "masm",
        title: "MASM",
        column: "MASM",
        summary: "How MASM reads a statement - one per line, typed data labels, `PROC` and `ENDP`, numbers with suffixes, `PTR`, `MACRO` - and every kind of statement spelled its way.",
        info: "MASM's own rules for a statement (ml64, for x64): one per line, names not case-sensitive by default, data labels that carry a type, numbers with a suffix rather than a prefix, `PTR` for sizes, `PROC` ... `ENDP` around a function, `END` at the end - with its traps, such as a data name standing for its contents, not its address.\n\nBelow the rules, every statement category from the Statements page, with only the MASM spelling.",
        rules: r#"One statement per line: `;` starts a comment, so there is no statement separator. A line ending in `\` continues on the next. Its parts, all optional: a name, the instruction or directive, its operands, a comment. The source file ends with the line `END`.

Names are made of letters, digits and `_ @ $ ?`, not starting with a digit. Traditionally MASM does not tell upper and lower case apart in names: `Msg` and `msg` are the same. `OPTION CASEMAP:NONE`, or `ml64 /Cp` ("preserve case"), makes them case-sensitive, which matters when linking with C; most ml64 sources start with that line.

Two kinds of label. A code label has a colon: `next:`; inside a `PROC` it is local to that procedure, and `next::` (two colons) makes it visible in the whole file. A data label has no colon and gets a type from its data: after `count DWORD 0`, `count` is a 4-byte variable, and `mov count, 1` needs no size. `@@:` is an anonymous label, reached with `@B` (back) and `@F` (forward).

The trap of typed labels: a data name stands for its contents, not its address. `mov rax, count` reads the value; the address is `OFFSET count`, or `lea rax, count`. In ml64 such references are relative to the instruction (RIP-relative) on their own.

`$` is the current address. `EQU` gives a name a value once, `=` a number that may change further down, `TEXTEQU` a piece of text. `LENGTHOF`, `SIZEOF` and `TYPE` give a variable's number of elements, its size in bytes and its element size: `mov ecx, SIZEOF msg`.

Numbers are decimal unless they carry a suffix: `2Ah` hexadecimal - with a leading digit, `0FFh`, or it reads as a name - binary `101010y` (`y`, since `b` is a hexadecimal digit), octal `52o` or `52q`, and `t` marks decimal when the default base is another. There is no `0x`. `.RADIX 16` changes the default base.

Strings stand in single or double quotes, without escapes: a new line is the bytes 13 and 10 (Windows ends a line with both), `msg BYTE "hi", 13, 10, 0`. A quote inside is written twice.

Data: `BYTE` (or `DB`), `WORD`/`DW`, `DWORD`/`DD`, `QWORD`/`DQ`, signed `SBYTE` to `SQWORD`, `REAL4` and `REAL8` for floating point. `?` leaves a value unset; `DUP` repeats: `buf BYTE 256 DUP(0)`.

Sizes, where the operands do not give one, are written with `PTR`: `mov DWORD PTR [rbx], 1`. Memory is in square brackets; a variable's name needs none.

Sections: `.code` and `.data`, or `name SEGMENT` ... `name ENDS` for any other. Microsoft's reference marks `.data?` (zeroed data) as 32-bit MASM only and `.const` (read-only) as going with `.MODEL`, which ml64 lacks. A function stands between `name PROC` and `name ENDP`; `PUBLIC name` exports a name, `EXTERN name:PROC` uses one from another file. `ALIGN 16` aligns to bytes. ml64 has no `.MODEL` and no `INVOKE`: arguments are set by hand, after the Windows x64 calling convention.

ml64 also writes the unwind information Windows needs to walk the stack: `name PROC FRAME`, then `.PUSHREG`, `.ALLOCSTACK` and `.ENDPROLOG` describe what the prologue did.

Comments: `;` to the end of the line; `COMMENT !` ... `!` around several lines, with any character as the delimiter.

Macros: `name MACRO a, b:=<1>` ... `ENDM`; `LOCAL lbl` inside gives a label a new name at every use, `EXITM` leaves early. `REPEAT 4` ... `ENDM`, `FOR r, <rax, rbx>` ... `ENDM` once per item, `WHILE`. Conditions: `IF`, `IFDEF`, `IFB` (argument left out), `ELSE`, `ENDIF`. `INCLUDE file` reads another source file, `INCLUDELIB lib` asks the linker for a library. `STRUCT` ... `ENDS` names the fields of a structure."#,
    },
];

fn find(slug: &str) -> Option<&'static AsmStatements> {
    ALL.iter().find(|a| a.slug == slug)
}

/// On an assembler's page: title, info and summary; the content is on the
/// page its title opens. Nothing for an assembler without one.
#[component]
pub fn AsmStatementsTile(slug: &'static str) -> Element {
    let Some(a) = find(slug) else {
        return rsx! {};
    };
    rsx! {
        Tile {
            title: "Statements",
            info: a.info,
            to: Route::AssemblerStatementsPage { name: a.slug.to_string() },
            p { class: NOTE_CLASS, "{a.summary}" }
        }
    }
}

/// /assem/assemblers/:name/statements.
#[component]
pub fn AssemblerStatementsPage(name: String) -> Element {
    let Some(a) = find(&name) else {
        return rsx! { PageNotFound { segments: vec!["assem".into(), "assemblers".into(), name, "statements".into()] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / "
                Link { class: "link link-primary link-hover", to: Route::AssemblersPage {}, "Assemblers" }
                " / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::AssemblerPage { name: a.slug.to_string() },
                    "{a.title}"
                }
                " / Statements"
            }
            h1 { class: "text-2xl font-semibold", "Statements in {a.column}" }
            p { class: NOTE_CLASS, "{a.summary}" }
            div { class: "gap-8 md:columns-2 xl:columns-3", RichText { class: "mb-3", text: a.rules } }
            p { class: NOTE_CLASS,
                "Every statement category of the "
                Link { class: "link link-primary link-hover", to: Route::StatementsPage {}, "Statements" }
                " page, the {a.column} way. Instructions, registers and blocks are the ISA's, not the assembler's, and are on that page."
            }
            AssemblerStatementTables { assembler: a.column }
        }
    }
}

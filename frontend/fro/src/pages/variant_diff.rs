//! The Diff page (/assem/diff, the Diff tile on Assem): every processor
//! family side by side on the same points; pick one and the others show
//! only where they differ from it. Register and system call facts
//! match variants.rs (whose programs were run under qemu); instruction
//! length, byte order and operand style are from the architecture manuals,
//! for the Linux targets the tools there build (mips = big-endian 32-bit,
//! ppc64le, riscv64).
use crate::app::Route;
use crate::components::{InfoButton, RichText};
use crate::pages::variants::VARIANTS;
use dioxus::prelude::*;
use dioxus_router::Link;

struct Facts {
    name: &'static str,
    /// One value per entry of POINTS, in that order.
    values: [&'static str; 9],
}

const POINTS: [&str; 9] = [
    "Bits",
    "General registers",
    "Instruction length",
    "Operands",
    "Byte order",
    "Asks Linux with",
    "Call number in",
    "Exit is number",
    "First argument in",
];

/// A column heading that is a link to its own modal: its title and text.
fn explain(point: &str) -> Option<(&'static str, &'static str)> {
    Some(match point {
        "Operands" => (
            "Operands - what an instruction works on",
            "How many values an instruction names, and whether one may be in memory.\n\nThree operands, as in add x0, x1, x2: two sources and a separate destination, all registers; memory is reached only by load and store instructions.\n\nTwo operands, as in add rax, rbx: the first is also the destination and is overwritten, and either one may be a memory address.",
        ),
        "Byte order" => (
            "Byte order - how a number lies in memory",
            "A number of several bytes is stored one byte per address. Little-endian puts the lowest byte first: 0x12345678 is stored as 78 56 34 12. Big-endian puts the highest byte first: 12 34 56 78.\n\nIt matters when a program reads memory byte by byte, or exchanges data with a machine of the other order.",
        ),
        "Call number in" => (
            "Call number - which request to Linux",
            "Every system call - a request to Linux, such as exit or write - has a number. The program puts it in this register before it asks.\n\nOn s390x a small number is part of the instruction itself: svc 1 is exit.",
        ),
        "Exit is number" => (
            "Exit - the system call that ends a program",
            "The number of the exit request on that family. Each family's Linux has its own table of system call numbers, so the same request has different numbers: exit is 60 on x86-64, 1 on 32-bit x86, 93 on AArch64, RISC-V and LoongArch, 4001 on 32-bit MIPS.",
        ),
        "First argument in" => (
            "First argument - what the request is about",
            "The register that holds a system call's first argument: for exit the exit code, for write where to write (1 is the screen). The next arguments go in the next registers, such as rsi and rdx after rdi on x86-64.",
        ),
        _ => return None,
    })
}

const LOAD_STORE: &str = "three; memory only by load/store";
const MEMORY_OK: &str = "two; memory allowed";

static FACTS: [Facts; 9] = [
    Facts {
        name: "x86-64",
        values: [
            "64",
            "16",
            "1-15 bytes",
            MEMORY_OK,
            "little",
            "syscall",
            "rax",
            "60",
            "rdi",
        ],
    },
    Facts {
        name: "x86 (32-bit)",
        values: [
            "32",
            "8",
            "1-15 bytes",
            MEMORY_OK,
            "little",
            "int 0x80",
            "eax",
            "1",
            "ebx",
        ],
    },
    Facts {
        name: "AArch64",
        values: [
            "64", "31", "4 bytes", LOAD_STORE, "little", "svc #0", "x8", "93", "x0",
        ],
    },
    Facts {
        name: "Arm 32-bit",
        values: [
            "32",
            "16, pc among them",
            "4 bytes (Thumb: 2 or 4)",
            LOAD_STORE,
            "little",
            "svc #0",
            "r7",
            "1",
            "r0",
        ],
    },
    Facts {
        name: "RISC-V",
        values: [
            "64",
            "32, one always 0",
            "4 bytes (compressed: 2)",
            LOAD_STORE,
            "little",
            "ecall",
            "a7",
            "93",
            "a0",
        ],
    },
    Facts {
        name: "PowerPC / POWER",
        values: [
            "64",
            "32",
            "4 bytes",
            LOAD_STORE,
            "little (ppc64le)",
            "sc",
            "r0",
            "1",
            "r3",
        ],
    },
    Facts {
        name: "s390x (IBM Z)",
        values: [
            "64",
            "16",
            "2, 4 or 6 bytes",
            MEMORY_OK,
            "big",
            "svc",
            "the instruction",
            "1",
            "r2",
        ],
    },
    Facts {
        name: "MIPS",
        values: [
            "32",
            "32, one always 0",
            "4 bytes",
            LOAD_STORE,
            "big",
            "syscall",
            "$v0",
            "4001",
            "$a0",
        ],
    },
    Facts {
        name: "LoongArch",
        values: [
            "64",
            "32, one always 0",
            "4 bytes",
            LOAD_STORE,
            "little",
            "syscall 0",
            "$a7",
            "93",
            "$a0",
        ],
    },
];

/// The Diff tile on Assem: its one line and its info text.
pub const SUMMARY: &str = "The processor families side by side: registers, instruction length, byte order, how each asks Linux.";
pub const INFO: &str = "A table of the nine processor families Linux runs on (the Linux page has a tile for each), compared on the same points: word size, registers, instruction length, operands, byte order, and how a program asks Linux for something. Pick a family and every other row shows only where it differs.";

#[component]
pub fn DiffPage() -> Element {
    // Every family in VARIANTS needs a FACTS entry.
    debug_assert_eq!(FACTS.len(), VARIANTS.len());
    let mut picked = use_signal(|| None::<&'static str>);
    let this = picked().and_then(|n| FACTS.iter().find(|f| f.name == n));
    let rows: Vec<&Facts> = match this {
        Some(t) => std::iter::once(t)
            .chain(FACTS.iter().filter(|f| f.name != t.name))
            .collect(),
        None => FACTS.iter().collect(),
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / Diff"
            }
            h1 { class: "text-2xl font-semibold", "Diff" }
            div { class: "text-xl", SyntaxLink {} }
            p { class: "text-sm leading-relaxed text-base-content/80",
                match this {
                    Some(t) => rsx! { "The first row is {t.name}. In every other row a value is shown only where that family differs from {t.name}; \"same\" means it does not. Pick it again to see every value." },
                    None => rsx! { "Every processor family Linux runs on, compared on the same points. Pick one to compare the others with it: they then show only where they differ." },
                }
            }
            div { class: "flex flex-wrap gap-2",
                for f in FACTS.iter() {
                    button {
                        key: "{f.name}",
                        class: if picked() == Some(f.name) { "btn btn-sm btn-neutral" } else { "btn btn-sm" },
                        onclick: move |_| picked.set(if picked() == Some(f.name) { None } else { Some(f.name) }),
                        "{f.name}"
                    }
                }
            }
            div { class: "overflow-x-auto",
                table { class: "table table-sm",
                    thead {
                        tr {
                            th { class: "text-sm", "Family" }
                            for p in POINTS {
                                th { key: "{p}", class: "text-sm",
                                    match explain(p) {
                                        Some((title, body)) => rsx! {
                                            InfoButton { title, body, label: p }
                                        },
                                        None => rsx! { "{p}" },
                                    }
                                }
                            }
                        }
                    }
                    tbody {
                        for f in rows {
                            tr {
                                key: "{f.name}",
                                class: if this.is_some_and(|t| t.name == f.name) { "font-semibold" } else { "" },
                                td { class: "text-sm",
                                    Link {
                                        class: "link link-primary link-hover",
                                        to: Route::LinuxEntryPage { entry: crate::pages::distros::slug(f.name) },
                                        "{f.name}"
                                    }
                                }
                                for (i , v) in f.values.iter().enumerate() {
                                    if this.is_some_and(|t| t.name != f.name && t.values[i] == *v) {
                                        td { key: "{i}", class: "text-xs text-base-content/50", "same" }
                                    } else {
                                        td { key: "{i}", class: "font-mono text-xs", "{v}" }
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

/// The same x86-64 instruction in each assembler's notation.
const SYNTAX_ROWS: [(&str, &str); 4] = [
    ("NASM, FASM", "`mov rax, [rbx]`"),
    ("MASM", "`mov rax, qword ptr [rbx]`"),
    (
        "GNU as, Intel syntax (the courses here)",
        "`mov rax, [rbx]` or `mov rax, qword ptr [rbx]`",
    ),
    ("GNU as, AT&T syntax (its default)", "`movq (%rbx), %rax`"),
];

const SYNTAX_TRAPS: [&str; 5] = [
    "Order: Intel syntax puts the destination first (`mov rax, rbx`); AT&T puts it last (`mov %rbx, %rax`).",
    "Memory notation: `[rbx+8]` in Intel syntax, `8(%rbx)` in AT&T.",
    "A bare name: in NASM, `mov rax, msg` loads the address of `msg`, and `[msg]` loads what is stored there. MASM and GNU as in Intel syntax read a bare `msg` as \"what is stored there\". That is the trap the x86-64 course warns about with `.equ len`.",
    "Size: NASM writes `qword`, MASM writes `qword ptr`, and AT&T puts a letter on the instruction (`movq`).",
    "Register names: for PowerPC, GNU as writes registers as bare numbers (`li 3, 42`) unless told otherwise.",
];

/// "Syntax" on top of the Diff page: how assemblers write the same thing.
#[component]
fn SyntaxLink() -> Element {
    rsx! {
        InfoButton { title: "Syntax - how each assembler writes it", label: "Syntax", wide: true,
            p { class: "mb-2 text-sm leading-relaxed text-base-content/80",
                "What differs between assemblers is how you write them. The same instruction in each:"
            }
            div { class: "mb-3 overflow-x-auto",
                table { class: "table table-sm",
                    thead {
                        tr {
                            th { class: "text-sm", "Assembler" }
                            th { class: "text-sm", "Written as" }
                        }
                    }
                    tbody {
                        for (who , how) in SYNTAX_ROWS {
                            tr { key: "{who}",
                                td { class: "text-sm", "{who}" }
                                td { RichText { text: how } }
                            }
                        }
                    }
                }
            }
            p { class: "mb-1 text-sm font-semibold", "The differences that catch people out" }
            ul { class: "list-disc space-y-1 pl-6",
                for t in SYNTAX_TRAPS {
                    li { key: "{t}", RichText { text: t, class: "text-base-content/80" } }
                }
            }
        }
    }
}

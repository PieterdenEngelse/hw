//! One line taken apart (/registers/top-down/compiler/add-line), the page the
//! compiler step of the Diagram links to: `%t1 = add i64 %a, %b → add rax,
//! rbx`, from the source line through the compiler's virtual registers,
//! register allocation and machine code to what the core does with it.
//! One topic in parts, so the parts are inline (CLAUDE.md).
//!
//! The x86-64 bytes (48 01 d8, 48 89 c1, 48 8d 0c 18) were checked with GNU
//! as and objdump, 2026-12-26. The AArch64 bytes are worked out from the
//! manual's bit layout, not assembled. The rest is from knowledge.
use crate::app::Route;
use crate::components::RichText;
use dioxus::prelude::*;
use dioxus_router::Link;

const TITLE: &str = "One line, step by step";
const SUMMARY: &str = "`%t1 = add i64 %a, %b → add rax, rbx` taken apart: what every part means, how the compiler gets from the left half to the right, and what the processor then does with it.";

const LINE: &str =
    "[[ir-reg|%t1]] = add i64 [[ir-reg|%a]], [[ir-reg|%b]]      \u{2192}      add [[rax]], [[rbx]]";

const SOURCE: &str = "The line is one step of a longer road. It starts with a line of source code that adds two variables, in C for instance:";
const C_CODE: &str = "long total = a + b;";
const SOURCE2: &str = "The variables `a`, `b` and `total` are names for values; nothing says where they live. The compiler's job is to decide that - and the arrow in the line is that decision, in its smallest form. The left half is how the compiler writes the addition while it works; the right half is what it finally puts into the program.";

/// (token, meaning) - the left half, part by part.
const LEFT: [(&str, &str); 6] = [
    ("[[ir-reg|%t1]]", "A new virtual register for the result. % marks a register in LLVM's language; t1 is just a name (a temporary)."),
    ("=", "Is defined as. In this form every register is written exactly once."),
    ("add", "The operation: integer addition. No register names, no size of the machine - just add."),
    ("i64", "The type: a 64-bit integer, which C's long is on 64-bit Linux. It decides the register size later: 64 bits means [[rax]], 32 would mean [[x86-parts|eax]]."),
    ("[[ir-reg|%a]]", "The virtual register holding the value of the variable a."),
    ("[[ir-reg|%b]]", "The virtual register holding b."),
];

const IR: &str = "Compilers such as Clang and the Rust compiler do not go from C to machine code in one leap. They first write the program in an in-between language, LLVM IR; the left half of the line is in it. Its registers are [[virtual-register|virtual registers]]: as many as the compiler wants, a new one for every value, and each written only once (static single assignment, SSA). [[ir-reg|%t1]] will never be overwritten; a later `total = total + 1` would get a [[ir-reg|%t2]].\n\nThat makes the next steps easy: for every value the compiler can see the one place it is made and all the places it is used.";

const SELECT: &str = "Next the compiler picks a machine instruction for `add i64` (instruction selection). x86-64's integer `add` has only two operands: `add rax, rbx` means rax = rax + rbx. The first register is both an input and the output - its old value, `a`, is overwritten by the sum. AArch64 has three operands (`add x0, x0, x1`: x0 = x0 + x1), so there the sum can go anywhere.";

const ALLOC: &str = "Then register allocation: every virtual register gets one of the 16 [[register-name|register names]]. Here the compiler chose [[ir-reg|%a]] → [[rax]], [[ir-reg|%b]] → [[rbx]], and [[ir-reg|%t1]] → [[rax]] too.\n\nThat last choice is allowed only because `a` is not needed after the addition: [[ir-reg|%a]] and [[ir-reg|%t1]] are never alive at the same time, so they can share [[rax]] (coalescing). The two-operand `add` then needs nothing else. If `a` were used again later, the compiler would have to copy it first, or use `lea`, which adds into a third register:";

/// (instructions, bytes, when) - the alternatives, bytes from GNU as.
const ALTERNATIVES: [(&str, &str, &str); 3] = [
    (
        "add rax, rbx",
        "48 01 d8",
        "a not needed afterwards: the sum replaces it",
    ),
    (
        "mov rcx, rax\nadd rcx, rbx",
        "48 89 c1\n48 01 d9",
        "a still needed: copy first, then add",
    ),
    (
        "lea rcx, [rax + rbx]",
        "48 8d 0c 18",
        "a still needed: one instruction, using the address adder",
    ),
];

const ALLOC2: &str = "Which names the compiler takes is also bound by rules: in a real function the two values would arrive in [[rdi]] and [[rsi]], the first two argument registers of the Linux calling convention, and a result to return must end in [[rax]]. [[rax]] and [[rbx]] here stand for whatever the allocator chose. When more values are alive than there are names, some are spilled to the stack in memory and loaded back later.";

const RIGHT: &str = "The right half is now an instruction of the program. In the Intel syntax used here the destination comes first: `add rax, rbx` adds [[rbx]] to [[rax]]. GNU's own AT&T syntax writes the same instruction the other way round, `addq %rbx, %rax`. Besides the sum, `add` sets the flags in [[rflags]]: zero, sign, carry, overflow - which a following `jz` or `jc` could test.\n\nThe assembler turns it into three bytes:";

/// (bytes, meaning) - add rax, rbx in machine code.
const BYTES: [(&str, &str); 3] = [
    ("48", "REX.W prefix: the operands are 64 bits. Without it, the same instruction would be add eax, ebx."),
    ("01", "The opcode: add a register to a register or memory."),
    ("d8", "ModRM, which registers: binary 11 011 000 - 11 register to register, 011 [[rbx]] (the source), 000 [[rax]] (the destination)."),
];

const CORE: &str = "When the program runs, the core handles the three bytes in steps - in a fast core overlapping with a hundred other instructions:\n\nFetch and decode: the bytes are read from the instruction cache and turned into one internal operation, add these two registers.\n\nRename: the core looks up which physical register holds [[rax]] and which holds [[rbx]] right now, and gives the result a fresh physical register - [[rax]] from now on means that one. The old value of `a` stays where it was until no instruction needs it any more. (The Three levels page explains this.)\n\nExecute: once both inputs are ready, the operation goes to an integer unit; an [[adder]] produces the 64-bit sum and the flags within one clock cycle.\n\nWrite back and retire: the sum lands in the new physical register, waiting instructions that read [[rax]] can start, and when every instruction before it has finished, the addition becomes final - the architectural [[rax]] now holds a + b.";

const ARM: &str = "The same line compiled for AArch64 skips the copying question: three operands let the sum go to any register. With `a` in [[x0]] and `b` in [[x1]]:";
const ARM_CODE: &str = "add x0, x0, x1        // bytes 00 00 01 8b";
const ARM2: &str = "Every AArch64 instruction is 4 bytes, here 0x8b010000 stored lowest byte first: the top bit (1) says 64 bits (0 would mean `add w0, w0, w1`), the next bits say add, and three 5-bit fields name the registers - 1 for [[x1]], 0 for [[x0]] and 0 for the destination [[x0]].";

#[component]
fn Part(heading: &'static str, children: Element) -> Element {
    rsx! {
        section { class: "mb-4",
            h2 { class: "mb-1 text-lg font-semibold", "{heading}" }
            {children}
        }
    }
}

#[component]
fn Code(text: &'static str) -> Element {
    rsx! {
        pre { class: "mb-3 break-inside-avoid overflow-x-auto rounded bg-base-200 p-2 font-mono text-xs",
            "{text}"
        }
    }
}

/// Two columns: code on the left, its explanation on the right; both
/// RichText, so register names in them are links.
#[component]
fn Pairs(head: (&'static str, &'static str), rows: Vec<(&'static str, &'static str)>) -> Element {
    rsx! {
        div { class: "mb-3 overflow-x-auto break-inside-avoid",
            table { class: "table table-sm",
                thead {
                    tr {
                        th { class: "text-sm", "{head.0}" }
                        th { class: "text-sm", "{head.1}" }
                    }
                }
                tbody {
                    for (code , what) in rows {
                        tr { key: "{code}",
                            td { class: "whitespace-pre",
                                RichText { class: "font-mono", text: code }
                            }
                            td {
                                RichText { text: what }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AddLinePage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::RegistersPage {}, "Registers" }
                " / "
                Link { class: "link link-primary link-hover", to: Route::RegistersTopDownPage {}, "Top-down" }
                " / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::RegistersTopDownCatPage {
                        cat: "compiler".into(),
                    },
                    "The compiler"
                }
                " / {TITLE}"
            }
            h1 { class: "text-2xl font-semibold", "{TITLE}" }
            RichText { class: "text-base-content/70", text: SUMMARY }
            div { class: "overflow-x-auto rounded bg-base-200 p-3",
                RichText { class: "whitespace-pre font-mono", text: LINE }
            }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                Part { heading: "1. Where it comes from",
                    RichText { text: SOURCE, class: "mb-2" }
                    Code { text: C_CODE }
                    RichText { text: SOURCE2 }
                }
                Part { heading: "2. The left half, part by part",
                    Pairs { head: ("Part", "Meaning"), rows: LEFT.to_vec() }
                }
                Part { heading: "3. Virtual registers",
                    RichText { text: IR }
                }
                Part { heading: "4. Choosing the instruction",
                    RichText { text: SELECT }
                }
                Part { heading: "5. Choosing the registers",
                    RichText { text: ALLOC, class: "mb-2" }
                    div { class: "mb-3 overflow-x-auto break-inside-avoid",
                        table { class: "table table-sm",
                            thead {
                                tr {
                                    th { class: "text-sm", "Instructions" }
                                    th { class: "text-sm", "Bytes" }
                                    th { class: "text-sm", "When" }
                                }
                            }
                            tbody {
                                for (ins , bytes , when) in ALTERNATIVES {
                                    tr { key: "{ins}",
                                        td { class: "whitespace-pre font-mono text-xs", "{ins}" }
                                        td { class: "whitespace-pre font-mono text-xs", "{bytes}" }
                                        td { class: "text-sm", "{when}" }
                                    }
                                }
                            }
                        }
                    }
                    RichText { text: ALLOC2 }
                }
                Part { heading: "6. The right half: add rax, rbx",
                    RichText { text: RIGHT, class: "mb-2" }
                    Pairs { head: ("Byte", "Meaning"), rows: BYTES.to_vec() }
                }
                Part { heading: "7. In the core",
                    RichText { text: CORE }
                    p { class: "mt-2 text-sm",
                        Link {
                            class: "link link-primary link-hover",
                            to: Route::RegisterLevelsPage {},
                            "Three levels: virtual, architectural, physical"
                        }
                    }
                }
                Part { heading: "8. The same on AArch64",
                    RichText { text: ARM, class: "mb-2" }
                    Code { text: ARM_CODE }
                    RichText { text: ARM2 }
                }
            }
        }
    }
}

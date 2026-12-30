//! The three levels of registers (/registers/about/renaming/levels, a tile
//! on the renaming page beside Hierarchy): virtual (the compiler's),
//! architectural (the program's) and physical (the core's), and the two
//! translations between them. One topic in parts, so the parts are inline
//! (CLAUDE.md).
//!
//! From knowledge, not checked against sources. The example's compiler
//! output is what GCC/Clang typically produce at -O2, written from memory.
use crate::app::Route;
use crate::components::RichText;
use dioxus::prelude::*;
use dioxus_router::Link;

pub const TITLE: &str = "Three levels";
pub const SUMMARY: &str = "Virtual registers in the compiler, architectural ones in the program, physical ones in the core - and the two translations between them.";
pub const INFO: &str = "How registers exist on three levels: the compiler's unlimited virtual registers, the fixed set of names an architecture defines, and the larger set of physical registers a fast core renames them onto. Who sees each level, how many there are, and what translates one into the next.";

/// (level, who sees it, how many, example)
const LEVELS: [(&str, &str, &str, &str); 3] = [
    (
        "Virtual",
        "the compiler",
        "unlimited",
        "%1, %2, %3 … in LLVM IR",
    ),
    (
        "Architectural",
        "the program, in assembly",
        "fixed: 16 on x86-64, 31 on AArch64",
        "rax … r15, x0 … x30",
    ),
    (
        "Physical",
        "only the core's hardware",
        "a few hundred per core",
        "the register file behind renaming",
    ),
];

const OVERVIEW: &str = "A register in an assembly program is the middle of three levels. Above it, a compiler works with as many registers as it likes. Below it, a fast core has far more registers than the program can name. Each level is translated into the next: by the compiler once, when the program is built, and by the core again for every instruction it runs.";

const VIRTUAL: &str = "While a compiler translates C or Rust, it gives every value its own register - a new one each time a value is computed, never reused. These virtual registers are unlimited, and each is written exactly once (static single assignment, SSA), which makes it easy to see where a value comes from and where it is used. LLVM, behind Clang and Rust, writes them as `%1`, `%2`; GCC's intermediate form has them too.\n\nThe function below takes `a` and `b` and returns (a+b)×(a−b). In LLVM's intermediate form the arguments are `%0` and `%1`, and each step gets a new register:";

const IR: &str =
    "%3 = add nsw i32 %0, %1\n%4 = sub nsw i32 %0, %1\n%5 = mul nsw i32 %3, %4\nret i32 %5";

const ALLOC: &str = "Virtual registers do not exist in any processor. The compiler's register allocator maps them onto the architectural ones when the program is built. Values whose lifetimes do not overlap can share a register; when more values are alive at once than there are registers, some are spilled - stored on the stack and loaded back when needed, which costs time. The calling convention fixes part of the mapping: on x86-64 Linux the arguments arrive in `rdi` and `rsi` and the result leaves in `rax`, on AArch64 in `w0`, `w1` and `w0`.\n\nThe same function after allocation:";

const ASM_X86: &str = "lea  eax, [rdi + rsi]   ; a + b\nsub  edi, esi           ; a - b\nimul eax, edi           ; times\nret";

const ASM_A64: &str = "add  w8, w0, w1         // a + b\nsub  w9, w0, w1         // a - b\nmul  w0, w8, w9         // times\nret";

const HAND: &str = "In hand-written assembly, as in the courses here, there is no virtual level: you are the register allocator, choosing names from the architectural set yourself.";

const ARCH: &str = "The architectural registers are the ones the instruction set defines: their names, their number, their width, the [[general-registers|general]] and [[special-registers|special]] ones and the [[vector-registers|vector]] ones. Every program sees exactly these, on every processor of the family - an x86-64 program from 2003 runs on today's chips because the 16 names still mean the same.\n\nTheir number is a compromise fixed in the instruction encoding: each register named costs bits, 4 for 16 registers, 5 for 32. More registers mean fewer spills but longer instructions. The part names - `eax`, `w0` - and what writing them does belong to this level too (the Hierarchy page).\n\nThe architectural registers are also what the operating system saves when it switches from one program to another, and what a debugger shows: the program's state, independent of how the core holds it.";

const PHYS: &str = "A fast out-of-order core has a register file with a few hundred physical registers, and a rename table that says which physical register holds each architectural name right now. Every instruction that writes a register gets a fresh physical one from a free list, and the table is updated; instructions that read the name are pointed at that physical register.\n\nSo three writes to `rax` in a row can land in three different physical registers, and instructions that only reuse the name no longer wait for one another. When an instruction retires - is final, in program order - the physical register that held the name's previous value goes back to the free list. If the core guessed a branch wrong, it throws the work away and restores the table; the architectural state is as if the wrong instructions never ran.\n\nA simple in-order core has no physical level of its own: one physical register per architectural name, as in most microcontrollers and small cores such as the Cortex-A55.";

const TRANSLATIONS: &str = "Virtual to architectural: the compiler's register allocator, once, at build time, in software. It can see the whole function and plan ahead, but it is bound by the number of names.\n\nArchitectural to physical: the core's rename stage, again for every instruction, at run time, in hardware. It sees only a window of a few hundred instructions, but it is not bound by the names - which is why it can undo the false dependencies the allocator had to create by reusing names.";

const OTHER: &str = "The words are not used consistently. Architectural registers are also called logical registers, and some texts call them virtual, because they are names rather than circuits.\n\nVirtual machines add another meaning. A virtual CPU has its own architectural registers; while it is not running, the hypervisor keeps their values in memory, and loads them into the real processor when it runs again. That is the architectural level saved and restored, not a fourth level.\n\nWith [[smt|SMT]] (Hyper-Threading) one core runs two [[thread|threads]]: each has its own complete set of architectural registers, and both are renamed onto one shared physical register file.";

#[component]
fn Part(heading: &'static str, children: Element) -> Element {
    rsx! {
        section { class: "mb-4",
            h2 { class: "mb-1 text-lg font-semibold", "{heading}" }
            {children}
        }
    }
}

/// A short listing, kept whole in a column.
#[component]
fn Code(text: &'static str) -> Element {
    rsx! {
        pre { class: "mb-3 break-inside-avoid overflow-x-auto rounded bg-base-200 p-2 font-mono text-xs",
            "{text}"
        }
    }
}

#[component]
pub fn RegisterLevelsPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::RegistersPage {}, "Registers" }
                " / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::RegisterTopicPage {
                        topic: "renaming".into(),
                    },
                    "More registers than names"
                }
                " / {TITLE}"
            }
            h1 { class: "text-2xl font-semibold", "{TITLE}" }
            RichText { class: "text-base-content/70", text: SUMMARY }
            div { class: "overflow-x-auto",
                table { class: "table table-sm",
                    thead {
                        tr {
                            th { class: "text-sm", "Level" }
                            th { class: "text-sm", "Who sees it" }
                            th { class: "text-sm", "How many" }
                            th { class: "text-sm", "Example" }
                        }
                    }
                    tbody {
                        for (level , who , many , example) in LEVELS {
                            tr { key: "{level}",
                                td { class: "text-sm font-semibold", "{level}" }
                                td { class: "text-sm", "{who}" }
                                td { class: "text-sm", "{many}" }
                                td { class: "text-sm", "{example}" }
                            }
                        }
                    }
                }
            }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                Part { heading: "Three levels", RichText { text: OVERVIEW } }
                Part { heading: "Virtual: the compiler's registers",
                    RichText { text: VIRTUAL, class: "mb-2" }
                    Code { text: IR }
                }
                Part { heading: "From virtual to architectural",
                    RichText { text: ALLOC, class: "mb-2" }
                    p { class: "mb-1 text-sm font-semibold", "x86-64" }
                    Code { text: ASM_X86 }
                    p { class: "mb-1 text-sm font-semibold", "AArch64" }
                    Code { text: ASM_A64 }
                    RichText { text: HAND }
                }
                Part { heading: "Architectural: the program's registers",
                    RichText { text: ARCH }
                }
                Part { heading: "Physical: the core's registers",
                    RichText { text: PHYS }
                }
                Part { heading: "Two translations",
                    RichText { text: TRANSLATIONS }
                }
                Part { heading: "Other meanings of the words",
                    RichText { text: OTHER }
                }
            }
        }
    }
}

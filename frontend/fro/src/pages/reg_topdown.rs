//! The two ways into registers on /registers, a tile each: Top-down
//! (/registers/top-down) starts from the software that works with
//! registers - variables, the compiler, assembly, the operating system, a
//! debugger - a tile per category, whose page (/registers/top-down/:cat)
//! holds the matching terms from course/terms.rs. Bottom-up
//! (/registers/bottom-up) starts from the hardware: the topics in
//! registers::TOPICS, each with its page under /registers/about/.
use crate::app::Route;
use crate::components::{plain, InfoButton, RichText, Tile, TileGrid};
use crate::course::terms;
use crate::pages::registers::TOPICS;
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

pub const TOP_DOWN_SUMMARY: &str = "From the software you know down to the chip: variables, the compiler, assembly, the operating system, a debugger.";
pub const TOP_DOWN_INFO: &str = "Registers seen from the software that works with them, starting from what a programmer already knows: variables, then what a compiler turns them into, the register names an assembly program uses, how the operating system and a debugger handle registers.";
pub const BOTTOM_UP_SUMMARY: &str = "From the chip up: what a register is, where it sits, what it is made of, and how far away everything else is.";
pub const BOTTOM_UP_INFO: &str = "Registers seen from the hardware: what a register is, where the register file sits in a core, a diagram of the chip, what registers are made of, why a core has more registers than names, and how long reading a value takes from each level.";

pub const MODES_SUMMARY: &str = "Two privilege levels decide which registers code may touch: programs in [[user-mode|user mode]] only the general and vector ones, the [[kernel]] also the [[msr|system registers]].";
pub const MODES_INFO: &str = "User mode and kernel mode seen from the registers: which registers a program may use and which only the kernel, how a system call or interrupt switches mode and what happens to the registers then, and the names on x86, Arm and Windows.";
/// A tile on /registers/user-kernel, with its page /registers/user-kernel/:set
/// holding the terms in order.
pub struct ModeSet {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
    pub terms: &'static [&'static str],
}

pub static MODE_SETS: [ModeSet; 7] = [
    ModeSet {
        slug: "registers",
        title: "Registers only",
        summary: "Which registers a program may use and which only the kernel: [[msr|system registers]], `cr3`, [[current-el|CurrentEL]].",
        info: "The registers each mode may touch: the general and vector ones in user mode, the system registers and control registers only in kernel mode, and the instructions that reach them.",
        terms: &["user-mode", "user-registers", "msr", "current-el", "privileged-instr", "context-switch"],
    },
    ModeSet {
        slug: "crossing",
        title: "The crossing",
        summary: "What happens to the registers when code goes from user mode into the kernel and back: [[system-call|system calls]], [[interrupt|interrupts]].",
        info: "Every way into the kernel and out again - system call, interrupt, return - and what the processor saves, loads and switches on the way, on Linux and Windows.",
        terms: &["system-call", "syscall-instr", "iretq", "idt", "interrupt", "context-switch", "windows-crossing", "kisystemcall64"],
    },
    ModeSet {
        slug: "families",
        title: "Per processor family",
        summary: "The privilege levels of each family: x86 [[rings]], Arm's [[exception-levels|exception levels]], RISC-V, MIPS, PowerPC, LoongArch.",
        info: "How each processor family divides privilege, under its own names and numbers - and which way round it counts.",
        terms: &["rings", "cpl", "exception-levels", "arm32-modes", "riscv-modes", "mips-modes", "ppc-states", "loongarch-plv"],
    },
    ModeSet {
        slug: "below-ring-0",
        title: "Below ring 0",
        summary: "What runs under the kernel: the hypervisor, [[vtl|VBS]], [[smm|SMM]], [[intel-me|Intel ME and AMD PSP]].",
        info: "The levels with more power than the kernel - the hypervisor, Windows' secure kernel, System Management Mode and the processors beside the processor - nicknamed ring -1, -2 and -3.",
        terms: &["vmx", "hyper-v", "vtl", "hvci", "smm", "intel-me"],
    },
    ModeSet {
        slug: "windows",
        title: "Windows",
        summary: "Kernel and user mode in Windows: [[ntoskrnl|ntoskrnl.exe]], [[ntdll|ntdll.dll]], drivers in either mode, [[irql|IRQL]].",
        info: "The Windows side on its own: the kernel and HAL, the DLLs a program calls instead of the kernel, kernel-mode and user-mode drivers, driver signing, IRQL, and the exception for a privileged instruction.",
        terms: &["ntoskrnl", "hal", "ntdll", "kernel32", "kernel-driver", "umdf", "driver-signing", "irql", "privileged-exception"],
    },
    ModeSet {
        slug: "history",
        title: "History",
        summary: "How the levels came about: [[multics|Multics]], the 8086 to AMD64, [[windows-nt|Windows NT]].",
        info: "Where rings come from and how x86 got its protection step by step, from Multics to the 286, 386 and AMD64, and the Windows NT kernel built on it.",
        terms: &["multics", "x86-generations", "rings", "windows-nt"],
    },
    ModeSet {
        slug: "faults",
        title: "When it goes wrong",
        summary: "What the processor does when user mode reaches too far: [[gpf|general protection fault]], [[page-fault|page fault]], [[segfault|segmentation fault]].",
        info: "The faults that follow a forbidden instruction or access, the address the processor keeps, and how Linux and Windows report it to the program.",
        terms: &["gpf", "privileged-exception", "page-fault", "fault-address", "segfault", "access-violation"],
    },
];

const TOP_DOWN_INTRO: &str = "Start from what you know. A program in Python, C or Rust has [[variable|variables]], as many as it likes. A compiler turns them into [[virtual-register|virtual registers]] and then fits those onto the few [[register-name|register names]] the processor has - the level an assembly program is written in. The operating system and a debugger work with those same names. Below them are the [[physical-register|physical registers]] in the chip: the Bottom-up tile on the Registers page starts there.";

pub struct Category {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
    /// The terms whose bodies make up the page, in order.
    pub terms: &'static [&'static str],
}

pub static CATEGORIES: [Category; 5] = [
    Category {
        slug: "variables",
        title: "Variables",
        summary: "Named values in a program - and the compiler deciding which live in a register and which in memory.",
        info: "What becomes of a variable from Python, C or Rust: in a register, on the stack or in the data section, and who decides.",
        terms: &["variable"],
    },
    Category {
        slug: "compiler",
        title: "The compiler",
        summary: "Unlimited virtual registers, fitted onto the few real names; what does not fit goes to the stack.",
        info: "How a compiler works with registers: virtual registers, register allocation, spilling, and the fast method JIT compilers use.",
        terms: &[
            "virtual-register",
            "register-allocation",
            "spilling",
            "linear-scan",
        ],
    },
    Category {
        slug: "assembly",
        title: "Assembly",
        summary: "The register names you write yourself: `rax`, `x0` - the general ones, the special ones, the vector ones.",
        info: "The level an assembly program works in: register names, and the general, special and vector registers of a processor.",
        terms: &[
            "register-name",
            "general-registers",
            "special-registers",
            "vector-registers",
        ],
    },
    Category {
        slug: "operating-system",
        title: "The operating system",
        summary: "Saves a thread's registers and loads another's; system calls take their arguments in registers.",
        info: "How Linux and Windows handle registers: the context switch between threads, and registers in system calls.",
        terms: &["context-switch", "thread"],
    },
    Category {
        slug: "debugger",
        title: "Debuggers",
        summary: "Stop a program and look at its registers, or change them: [[gdb]], lldb, Visual Studio, x64dbg.",
        info: "Reading and changing registers in a debugger on Linux and Windows, also for Arm programs under qemu.",
        terms: &["debugger"],
    },
];

fn crumb(rest: Element) -> Element {
    rsx! {
        div { class: "text-sm",
            Link { class: "link link-primary link-hover", to: Route::RegistersPage {}, "Registers" }
            {rest}
        }
    }
}

#[component]
pub fn RegistersTopDownPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            {crumb(rsx! { " / Top-down" })}
            h1 { class: "text-2xl font-semibold", "Top-down" }
            RichText { text: TOP_DOWN_INTRO }
            TileGrid {
                for c in CATEGORIES.iter() {
                    Tile {
                        key: "{c.slug}",
                        title: c.title,
                        info: plain(c.info),
                        to: Route::RegistersTopDownCatPage { cat: c.slug.to_string() },
                        RichText { class: "text-base-content/70", text: c.summary }
                        div { class: "text-sm", DiagramLink { here: c.slug } }
                    }
                }
            }
        }
    }
}

#[component]
pub fn RegistersTopDownCatPage(cat: String) -> Element {
    let Some(c) = CATEGORIES.iter().find(|c| c.slug == cat) else {
        return rsx! { PageNotFound { segments: vec!["registers".into(), "top-down".into(), cat] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            {
                crumb(rsx! {
                    " / "
                    Link { class: "link link-primary link-hover", to: Route::RegistersTopDownPage {}, "Top-down" }
                    " / {c.title}"
                })
            }
            h1 { class: "text-2xl font-semibold", "{c.title}" }
            RichText { class: "text-base-content/70", text: c.summary }
            div { class: "text-xl", DiagramLink { here: c.slug } }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for t in c.terms.iter().filter_map(|k| terms::term(k)) {
                    section { key: "{t.key}", class: "mb-4 break-inside-avoid",
                        h2 { class: "mb-1 text-lg font-semibold", "{t.title}" }
                        RichText { text: t.body }
                    }
                }
            }
        }
    }
}

#[component]
pub fn RegistersModesPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            {crumb(rsx! { " / User and Kernel mode" })}
            h1 { class: "text-2xl font-semibold", "User and Kernel mode" }
            RichText { class: "text-base-content/70", text: MODES_SUMMARY }
            TileGrid {
                for m in MODE_SETS.iter() {
                    Tile {
                        key: "{m.slug}",
                        title: m.title,
                        info: plain(m.info),
                        to: Route::RegistersModeSetPage { set: m.slug.to_string() },
                        RichText { class: "text-base-content/70", text: m.summary }
                    }
                }
            }
        }
    }
}

#[component]
pub fn RegistersModeSetPage(set: String) -> Element {
    let Some(m) = MODE_SETS.iter().find(|m| m.slug == set) else {
        return rsx! { PageNotFound { segments: vec!["registers".into(), "user-kernel".into(), set] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            {
                crumb(rsx! {
                    " / "
                    Link { class: "link link-primary link-hover", to: Route::RegistersModesPage {}, "User and Kernel mode" }
                    " / {m.title}"
                })
            }
            h1 { class: "text-2xl font-semibold", "{m.title}" }
            RichText { class: "text-base-content/70", text: m.summary }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for t in m.terms.iter().filter_map(|k| terms::term(k)) {
                    section { key: "{t.key}", class: "mb-4 break-inside-avoid",
                        h2 { class: "mb-1 text-lg font-semibold", "{t.title}" }
                        RichText { text: t.body }
                    }
                }
            }
        }
    }
}

#[component]
pub fn RegistersBottomUpPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            {crumb(rsx! { " / Bottom-up" })}
            h1 { class: "text-2xl font-semibold", "Bottom-up" }
            RichText { class: "text-base-content/70", text: BOTTOM_UP_SUMMARY }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for t in TOPICS.iter() {
                    section { key: "{t.slug}", class: "mb-4 break-inside-avoid",
                        h2 { class: "mb-1 text-lg font-semibold",
                            Link {
                                class: "link link-primary link-hover",
                                to: Route::RegisterTopicPage { topic: t.slug.to_string() },
                                "{t.heading}"
                            }
                        }
                        RichText { class: "text-base-content/70", text: t.summary }
                    }
                }
            }
        }
    }
}

/// One step of the flow: the category it belongs to (or "" for the
/// hardware), its title, an example in code, and what happens there.
/// `explained`: the example links to a page that takes it apart (a plain flag: a Route here would stop the consts from being
/// promoted to the &'static the boxes take).
#[derive(PartialEq)]
struct Step {
    key: &'static str,
    title: &'static str,
    example: &'static str,
    what: &'static str,
    explained: bool,
}

const SOFTWARE: [Step; 3] = [
    Step {
        key: "variables",
        title: "Your program",
        example: "total = a + b",
        what: "Variables: as many as you like, with names you choose. Nothing here says where a value lives.",
        explained: false,
    },
    Step {
        key: "compiler",
        title: "The compiler",
        example: "%t1 = add i64 %a, %b   \u{2192}   add rax, rbx",
        what: "First a virtual register for every value, unlimited. Register allocation then fits them onto the 16 or 32 names; what does not fit is spilled to the stack in memory.",
        explained: true,
    },
    Step {
        key: "assembly",
        title: "The program in machine code",
        // Bytes from GNU as 2.46 and objdump (x86-64, and the aarch64 cross
        // binutils), 2026-12-30: 48 01 d8 and the word 8b010000.
        example: "48 01 d8 = add rax, rbx   \u{00b7}   8b010000 = add x0, x0, x1",
        what: "Machine code is the numbers the processor runs; assembly is the same instruction written as text, and the assembler turns each line into its bytes. Register names, the architectural registers: the level you write in assembly, and the only one a program sees.",
        explained: false,
    },
];

/// Side by side: both work with the values behind the names while a
/// program is stopped.
const BESIDE: [Step; 2] = [
    Step {
        key: "operating-system",
        title: "The operating system",
        example: "context switch: rax \u{2026} \u{2192} memory",
        what: "Stores a thread's register values in memory and loads another's; a system call takes its arguments in registers.",
        explained: false,
    },
    Step {
        key: "debugger",
        title: "A debugger",
        example: "p/x $rax",
        what: "Asks the operating system for a stopped thread's saved values, shows them and can change them - names only.",
        explained: false,
    },
];

const HARDWARE: [Step; 2] = [
    Step {
        key: "",
        title: "The core's rename table",
        example: "rax \u{2192} physical register 137",
        what: "Which physical register stands behind each name at this moment; it changes with every write. No software sees it.",
        explained: false,
    },
    Step {
        key: "",
        title: "The register file",
        example: "a few hundred physical registers",
        what: "The bit cells that really hold the values. The Bottom-up tile on the Registers page starts here.",
        explained: false,
    },
];

/// "Diagram" on a category's tile and page: the whole flow from a variable
/// to the bit cells, with that category's step set apart by a heavy border
/// (`here: ""` sets none apart: the Top-down tile on the Registers page).
#[component]
pub(crate) fn DiagramLink(here: &'static str) -> Element {
    rsx! {
        InfoButton { title: "Diagram - from a variable to the register file", label: "Diagram", wide: true,
            FlowDiagram { here }
        }
    }
}

#[component]
fn FlowDiagram(here: &'static str) -> Element {
    let arrow = "text-center text-lg leading-none text-base-content/60";
    let band = "mb-1 text-sm font-semibold";
    rsx! {
        div { class: "flex flex-col gap-1",
            div { class: "rounded-box border-2 border-dashed border-base-content/40 p-2",
                p { class: band, "Software" }
                div { class: "flex flex-col gap-1",
                    for (i , s) in SOFTWARE.iter().enumerate() {
                        div { key: "{s.key}", class: "flex flex-col gap-1",
                            if i > 0 {
                                p { class: arrow, "\u{2193}" }
                            }
                            StepBox { step: s, here }
                        }
                    }
                    p { class: arrow, "\u{2193}" }
                    div { class: "grid gap-1 md:grid-cols-2",
                        for s in BESIDE.iter() {
                            StepBox { key: "{s.key}", step: s, here }
                        }
                    }
                }
            }
            p { class: arrow, "\u{2193}" }
            div { class: "rounded-box border-2 border-dashed border-base-content/40 p-2",
                p { class: band, "Hardware" }
                div { class: "flex flex-col gap-1",
                    for (i , s) in HARDWARE.iter().enumerate() {
                        div { key: "{s.title}", class: "flex flex-col gap-1",
                            if i > 0 {
                                p { class: arrow, "\u{2193}" }
                            }
                            StepBox { step: s, here }
                        }
                    }
                }
            }
            p { class: "mt-2 text-sm leading-relaxed text-base-content/70",
                "One value all the way down: the variable total becomes a virtual register in the compiler, then the name rax in the program, which the core maps onto a physical register in the register file. The operating system and a debugger work with the name; the heavy border marks this page's place in the flow."
            }
        }
    }
}

#[component]
fn StepBox(step: &'static Step, here: &'static str) -> Element {
    let border = if !step.key.is_empty() && step.key == here {
        "border-2 border-base-content"
    } else {
        "border border-base-content/40"
    };
    rsx! {
        div { class: "rounded {border} bg-base-200 px-3 py-2",
            p { class: "text-sm font-semibold", "{step.title}" }
            if step.explained {
                Link {
                    class: "link link-primary link-hover font-mono text-xs",
                    to: Route::AddLinePage {},
                    "{step.example}"
                }
            } else {
                p { class: "font-mono text-xs", "{step.example}" }
            }
            p { class: "text-sm leading-relaxed text-base-content/80", "{step.what}" }
        }
    }
}

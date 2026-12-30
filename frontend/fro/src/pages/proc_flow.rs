//! "Diagram" on every tile of /processor and on each part's page: one
//! instruction, `add rax, [rbx]`, followed through the processor - the
//! address translated (Paging), searched in the caches, fetched from
//! memory, added in an execution unit, written to a register - inside a
//! core frame and a chip frame. The part the tile is about gets a heavy
//! border, as the flow diagram on /registers/top-down does.
use crate::components::{InfoButton, RichText};
use dioxus::prelude::*;

/// The steps under the diagram, numbered as in its boxes (plain digits: pde, no circled ones).
const STEPS: [&str; 8] = [
    "1. [[register-file|Registers]]: `rbx` holds the address - a virtual one, like every address a program uses. About 0 cycles.",
    "2. [[paging|Paging]]: the [[tlb|TLB]] turns it into a physical address and checks the page's rights. On a miss the [[page-table|page tables]] in memory are walked first, which takes far longer. About 1 cycle on a hit.",
    "3. [[cache|L1 cache]]: searched first. About 4-5 cycles.",
    "4. L2 cache: searched when L1 does not have it. About 12-14 cycles.",
    "5. L3 cache: shared by all cores of the chip. About 40-50 cycles.",
    "6. [[memory|Memory]] (RAM), outside the chip, when no cache has it: some 200-300 cycles. On the way back the value is copied into L3, L2 and L1, so the next read is fast.",
    "7. [[execution-unit|Execution units]]: an adder adds the value to `rax`. 1 cycle.",
    "8. Registers again: the sum goes into a new [[physical-register|physical register]], which the name `rax` now stands for. With [[smt|SMT]] these are the registers of this [[thread]]; the other thread on the core has its own.",
];

#[component]
pub fn ProcessorDiagramLink(here: &'static str) -> Element {
    rsx! {
        InfoButton {
            title: "Diagram - one instruction through the processor",
            label: "Diagram",
            wide: true,
            ProcessorFlow { here }
        }
    }
}

fn frame(on: bool) -> &'static str {
    if on {
        "border-[3px] border-solid border-base-content"
    } else {
        "border-2 border-dashed border-base-content/40"
    }
}

fn solid(on: bool) -> &'static str {
    if on {
        "border-[3px] border-base-content"
    } else {
        "border border-base-content/40"
    }
}

/// A part: a solid box with a title (RichText, so it can link) and a line
/// on what happens there.
#[component]
fn Unit(title: &'static str, note: &'static str, on: bool) -> Element {
    rsx! {
        div { class: "flex-1 rounded {solid(on)} bg-base-100 px-2 py-1",
            RichText { class: "font-semibold", text: title }
            RichText { class: "text-base-content/70", text: note }
        }
    }
}

#[component]
fn Arrow(text: &'static str) -> Element {
    rsx! {
        p { class: "flex-none self-center text-center text-lg leading-none text-base-content/60", "{text}" }
    }
}

#[component]
fn ProcessorFlow(here: &'static str) -> Element {
    let on = |k: &str| here == k;
    let label = "mb-1 text-base-content/80";
    rsx! {
        div { class: "flex flex-col gap-3",
            RichText {
                class: "text-base-content/80",
                text: "One instruction, `add rax, [rbx]`: add the value in memory at the address in `rbx` to `rax`. The numbers follow it; the heavy border marks this tile's part.",
            }
            div { class: "flex flex-col gap-2 md:flex-row md:items-stretch",
                // The chip: the cores and what they share.
                div { class: "flex-1 rounded-box {frame(on(\"chip\"))} p-2",
                    RichText { class: label, text: "[[chip|The chip]] - dashed: a frame around what sits on it" }
                    div { class: "flex flex-col gap-2 md:flex-row md:items-stretch",
                        // One core: what it has for itself.
                        div { class: "flex-[3] rounded-box {frame(on(\"cores\"))} p-2",
                            RichText { class: label, text: "[[core|One core]] - dashed: a frame around what each core has for itself" }
                            div { class: "flex flex-col gap-1 md:flex-row md:items-stretch",
                                div { class: "flex flex-1 flex-col gap-1 rounded {solid(on(\"registers\"))} bg-base-100 px-2 py-1",
                                    RichText { class: "font-semibold", text: "1, 8 [[register-file|Registers]]" }
                                    RichText { class: "text-base-content/70", text: "With [[smt|SMT]] a set for each thread:" }
                                    div { class: "flex gap-1",
                                        div { class: "flex-1 rounded {solid(on(\"threads\"))} px-1 text-center",
                                            RichText { text: "[[thread|thread A]]" }
                                        }
                                        div { class: "flex-1 rounded {solid(on(\"threads\"))} px-1 text-center",
                                            RichText { text: "[[thread|thread B]]" }
                                        }
                                    }
                                    RichText { class: "text-base-content/70", text: "`rbx` gives the address; `rax` gets the sum." }
                                }
                                Arrow { text: "\u{2192}" }
                                Unit {
                                    title: "2 [[paging|Paging]]",
                                    note: "The [[tlb|TLB]]: virtual address to physical, rights checked.",
                                    on: on("paging"),
                                }
                                Arrow { text: "\u{2192}" }
                                Unit {
                                    title: "3 [[cache|L1]]",
                                    note: "This core's own, the smallest and fastest.",
                                    on: on("caches"),
                                }
                                Arrow { text: "\u{2192}" }
                                Unit {
                                    title: "4 [[cache|L2]]",
                                    note: "This core's own, larger.",
                                    on: on("caches"),
                                }
                            }
                            Arrow { text: "\u{2193} the value comes back \u{2193}" }
                            div { class: "flex flex-col gap-1 md:flex-row md:items-stretch",
                                Unit {
                                    title: "7 [[execution-unit|Execution units]]",
                                    note: "An adder adds the value to `rax`. With [[smt|SMT]] both threads share these, in the same cycle.",
                                    on: on("execution-units"),
                                }
                                Arrow { text: "\u{2192} 8 into the registers" }
                            }
                        }
                        div { class: "flex flex-1 flex-col gap-1",
                            Arrow { text: "\u{2192}" }
                            Unit {
                                title: "5 [[cache|L3]]",
                                note: "Shared by the cores, larger still.",
                                on: on("caches"),
                            }
                            div { class: "rounded-box border-2 border-dashed border-base-content/40 px-2 py-1",
                                RichText { class: "text-base-content/70", text: "The [[core|other cores]], each with the same as this one." }
                            }
                        }
                    }
                }
                Arrow { text: "\u{2192}" }
                div { class: "flex md:w-48",
                    Unit {
                        title: "6 [[memory|Memory (RAM)]]",
                        note: "Outside the chip; also holds the [[page-table|page tables]].",
                        on: on("memory"),
                    }
                }
            }
            div { class: "gap-6 md:columns-2",
                for (i , s) in STEPS.iter().enumerate() {
                    div { key: "{i}", class: "mb-1 break-inside-avoid",
                        RichText { class: "text-base-content/80", text: *s }
                    }
                }
            }
            RichText {
                class: "text-base-content/70",
                text: "Dashed frames are not parts: they only group what is inside them - the core frame what each core has for itself, the chip frame what sits on the chip. Solid boxes are the parts. The cycle counts are typical for a current PC core and differ per processor.",
            }
        }
    }
}

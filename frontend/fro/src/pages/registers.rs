//! The Registers page (/registers, the header's Registers link): what a
//! register is, where registers physically are, and a tile per processor
//! family (the nine of variants.rs) whose title opens /registers/:family,
//! the family's own page with its registers.
//!
//! Register names and roles are from each architecture's manual and ABI,
//! from knowledge, not checked against them; the general registers and
//! system call registers match variants.rs, whose programs were run. Cache
//! sizes and latencies are rough values for current desktop processors.
use crate::app::Route;
use crate::components::{plain, InfoButton, RichText, Tile, TileGrid};
use crate::course::terms;
use crate::pages::distros::slug;
use crate::pages::PageNotFound;
use crate::pages::{reg_hierarchy, reg_levels, reg_topdown};
use dioxus::prelude::*;
use dioxus_router::Link;

#[derive(PartialEq)]
pub struct RegFamily {
    pub name: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
    /// RichText: the general registers, the special ones, the vector ones.
    pub body: &'static str,
}

pub static FAMILIES: [RegFamily; 9] = [
    RegFamily {
        name: "x86-64",
        summary: "16 general registers of 64 bits, each also usable as 32, 16 and 8 bits.",
        info: "The register set grew in steps: 16-bit on the 8086 (1978), 32-bit with the 386 (1985), 64-bit and twice as many with AMD64 (2003). Every older size is still reachable by its old name.",
        body: "General: [[rax]], [[rbx]], [[rcx]], [[rdx]], [[rsi]], [[rdi]], [[rbp]], [[rsp]], [[r8-r15|r8]]-[[r8-r15|r15]]. Their lower parts have names of their own: [[x86-parts|eax]] (32 bits), [[x86-parts|ax]] (16), [[x86-parts|al]] (8) - and [[r8-r15|r8d]], [[r8-r15|r8w]], [[r8-r15|r8b]]. Writing a 32-bit part clears the upper 32 bits; writing 8 or 16 bits does not.\n\nSpecial: [[rsp]] is the stack pointer, [[rip]] the address of the next instruction (readable only as `[rip + name]`), [[rflags]] the flags that `cmp` sets and `je` reads. [[fs-gs|fs]] and [[fs-gs|gs]] point at per-thread data.\n\nVectors: [[xmm|xmm0]]-[[xmm|xmm15]] (128 bits, SSE), widened to [[ymm]] (256, AVX); with AVX-512 [[zmm|zmm0]]-[[zmm|zmm31]] (512) and the mask registers [[x86-k|k0]]-[[x86-k|k7]]. The old x87 floating-point stack [[x87|st0]]-[[x87|st7]] is still there.",
    },
    RegFamily {
        name: "x86 (32-bit)",
        summary: "8 general registers of 32 bits, some with fixed jobs.",
        info: "The 386's set (1985). With only 8 registers, a 32-bit program keeps much more in memory than an x86-64 one does.",
        body: "General: [[i386-gp|eax]], [[i386-gp|ebx]], [[i386-gp|ecx]], [[i386-gp|edx]], [[i386-gp|esi]], [[i386-gp|edi]], [[i386-gp|ebp]], [[i386-esp|esp]], with 16-bit [[i386-parts|ax]] … and 8-bit [[i386-parts|al]], [[i386-parts|ah]] (the second byte) … parts. Several have a job some instruction insists on: [[i386-gp|ecx]] counts for `loop`, [[i386-gp|esi]] and [[i386-gp|edi]] are the string instructions' source and destination, [[i386-gp|edx]]:[[i386-gp|eax]] hold `mul`'s double-size result.\n\nSpecial: [[i386-esp|esp]] the stack pointer, [[i386-eip|eip]] the next instruction (not readable directly), [[rflags|eflags]], and the segment registers [[x86-seg|cs]], [[x86-seg|ds]], [[x86-seg|ss]], [[x86-seg|es]], [[x86-seg|fs]], [[x86-seg|gs]].\n\nVectors: x87 [[x87|st0]]-[[x87|st7]], MMX [[mmx|mm0]]-[[mmx|mm7]] (sharing the x87 registers), SSE [[xmm|xmm0]]-[[xmm|xmm7]].",
    },
    RegFamily {
        name: "AArch64",
        summary: "31 general registers of 64 bits, plus a zero register and a separate stack pointer.",
        info: "Arm designed the 64-bit set fresh (2011) instead of widening the 32-bit one: more registers, and no program counter among them.",
        body: "General: [[a64-x|x0]]-[[a64-x|x30]], with [[a64-w|w0]]-[[a64-w|w30]] as their lower 32 bits (writing a `w` clears the upper half). By convention [[x29]] is the frame pointer and [[x30]] the link register, where `bl` puts the return address.\n\nSpecial: register number 31 means either [[a64-sp|sp]], the stack pointer, or [[a64-zr|xzr]]/[[a64-zr|wzr]], which reads as 0 and ignores writes - the instruction decides which. The program counter ([[pc]]) is not a register you can name. The flags N, Z, C, V live in [[pstate|PSTATE]].\n\nVectors: [[a64-v|v0]]-[[a64-v|v31]], 128 bits, for floating point and SIMD; seen as [[a64-v|q]] (128), [[a64-v|d]] (64), [[a64-v|s]] (32), [[a64-v|h]] (16), [[a64-v|b]] (8). SVE adds [[sve-z|z0]]-[[sve-z|z31]] of a length the processor chooses, and predicate registers [[sve-p|p0]]-[[sve-p|p15]].",
    },
    RegFamily {
        name: "Arm 32-bit",
        summary: "16 registers of 32 bits - the program counter is one of them.",
        info: "The original Arm design (1985). Making the program counter an ordinary register was its trick: any instruction that writes `r15` is a jump.",
        body: "General: [[arm32-r|r0]]-[[arm32-r|r12]].\n\nSpecial, but still numbered: [[arm32-sp|r13]] is [[arm32-sp|sp]], the stack pointer; [[arm32-lr|r14]] is [[arm32-lr|lr]], the link register; [[arm32-pc|r15]] is [[arm32-pc|pc]], the program counter - `mov pc, lr` returns from a function. Flags and mode are in [[cpsr|CPSR]].\n\nVectors (VFP and NEON): [[vfp|s0]]-[[vfp|s31]] (32 bits), overlapping [[vfp|d0]]-[[vfp|d31]] (64), overlapping [[vfp|q0]]-[[vfp|q15]] (128).",
    },
    RegFamily {
        name: "RISC-V",
        summary: "32 integer registers, one always 0 - and no flags register at all.",
        info: "Designed at Berkeley (2010) to be simple: no flags, no special cases, the program counter not a register. Branches compare two registers themselves.",
        body: "General: [[rv-x|x0]]-[[rv-x|x31]], 64 bits on RV64; [[rv-zero|x0]] always reads 0. Written by their role in the calling convention: [[rv-zero|zero]], [[rv-ra|ra]] (return address), [[rv-sp|sp]], [[rv-gp-tp|gp]], [[rv-gp-tp|tp]], [[rv-x|t0]]-[[rv-x|t6]] (temporaries), [[rv-x|s0]]-[[rv-x|s11]] (saved), [[rv-x|a0]]-[[rv-x|a7]] (arguments and results).\n\nSpecial: [[rv-pc|pc]], readable only through `auipc`. No flags: `beq a0, a1, label` compares and branches in one. Control and status registers ([[rv-csr|CSRs]]) are reached with `csrr` and `csrw`.\n\nFloating point: [[rv-f|f0]]-[[rv-f|f31]] (F and D extensions). Vectors: [[rv-v|v0]]-[[rv-v|v31]] (V extension), of a length the processor chooses.",
    },
    RegFamily {
        name: "PowerPC / POWER",
        summary: "32 general registers, plus a link, a count and a condition register.",
        info: "IBM's design (1990s, with Apple and Motorola). Jumps and loops get registers of their own, apart from the general ones.",
        body: "General: [[ppc-r|r0]]-[[ppc-r|r31]], written as bare numbers by GNU as (`li 3, 42`). [[ppc-r1|r1]] is the stack pointer, [[ppc-r2|r2]] the table of contents (where global data is found), [[ppc-r|r3]]-[[ppc-r|r10]] arguments. [[ppc-r|r0]] reads as 0 in address calculations.\n\nSpecial: [[ppc-lr|LR]], the link register (return address); [[ppc-ctr|CTR]], the count register, for loops (`bdnz`) and jumps to a computed address; [[ppc-cr|CR]], the condition register, eight 4-bit fields so several comparisons can be kept at once; [[ppc-xer|XER]] for carry and overflow.\n\nFloating point: [[ppc-f|f0]]-[[ppc-f|f31]]. Vectors: VSX [[ppc-vs|vs0]]-[[ppc-vs|vs63]] (128 bits), the first 32 overlapping the floating-point registers.",
    },
    RegFamily {
        name: "s390x (IBM Z)",
        summary: "16 general registers of 64 bits, and the program status word.",
        info: "Descends from the System/360 (1964), whose 16 general registers it keeps; widened to 64 bits in 2000.",
        body: "General: [[s390-r|%r0]]-[[s390-r|%r15]]. By convention [[s390-r15|%r15]] is the stack pointer, [[s390-r|%r14]] the return address, [[s390-r|%r2]]-[[s390-r|%r6]] arguments, [[s390-r|%r2]] the result.\n\nSpecial: the [[psw|PSW]] (program status word) holds the address of the next instruction and the condition code - two bits that a comparison sets and a branch tests. Access registers [[s390-a|%a0]]-[[s390-a|%a15]]; Linux keeps the thread pointer in [[s390-a|%a0]] and [[s390-a|%a1]].\n\nFloating point: [[s390-f|%f0]]-[[s390-f|%f15]]. Vectors: [[s390-v|%v0]]-[[s390-v|%v31]] (128 bits, since the z13), the first 16 overlapping the floating-point registers.",
    },
    RegFamily {
        name: "MIPS",
        summary: "32 registers, [[mips-zero|$zero]] always 0, and [[mips-hilo|HI]]/[[mips-hilo|LO]] for multiplying.",
        info: "Stanford's design (1981) and the classic teaching processor: regular, with no flags. Branches compare registers.",
        body: "General: [[mips-r|$0]]-[[mips-r|$31]], written by role: [[mips-zero|$zero]], [[mips-at|$at]] (the assembler's own temporary), [[mips-r|$v0]]-[[mips-r|$v1]] (results, and the system call number), [[mips-r|$a0]]-[[mips-r|$a3]] (arguments), [[mips-r|$t0]]-[[mips-r|$t9]] (temporaries), [[mips-r|$s0]]-[[mips-r|$s7]] (saved), [[mips-r|$k0]]-[[mips-r|$k1]] (for the kernel), [[mips-r|$gp]], [[mips-sp|$sp]], [[mips-r|$fp]], [[mips-ra|$ra]] (return address).\n\nSpecial: [[mips-hilo|HI]] and [[mips-hilo|LO]] receive a multiplication's double-size result and a division's quotient and remainder; `mfhi`/`mflo` copy them out. [[pc]] is not a named register. No flags.\n\nFloating point: [[mips-f|$f0]]-[[mips-f|$f31]], in coprocessor 1.",
    },
    RegFamily {
        name: "LoongArch",
        summary: "32 general registers, [[la-zero|$zero]] always 0, no flags.",
        info: "Loongson's own design (2021), regular in the MIPS and RISC-V way.",
        body: "General: [[la-r|$r0]]-[[la-r|$r31]], written by role: [[la-zero|$zero]], [[la-ra|$ra]] ([[la-ra|$r1]]), [[la-r|$tp]] ([[la-r|$r2]], thread pointer), [[la-sp|$sp]] ([[la-sp|$r3]]), [[la-r|$a0]]-[[la-r|$a7]] (arguments; [[la-r|$a7]] the system call number), [[la-r|$t0]]-[[la-r|$t8]], [[la-r|$s0]]-[[la-r|$s8]], [[la-r|$fp]]; [[la-r|$r21]] is reserved.\n\nSpecial: [[pc]], not named. No integer flags; floating-point comparisons go to the condition flags [[la-fcc|$fcc0]]-[[la-fcc|$fcc7]].\n\nFloating point: [[la-f|$f0]]-[[la-f|$f31]]. Vectors: LSX [[la-vr|$vr0]]-[[la-vr|$vr31]] (128 bits) and LASX [[la-xr|$xr0]]-[[la-xr|$xr31]] (256), overlapping the floating-point registers.",
    },
];

const WHERE: &str = "Registers are not in [[memory]], and not in a [[cache]] either. They are a block of circuits inside each [[core|processor core]], the [[register-file|register file]], right next to the [[execution-unit|execution units]] - the [[adder|adders]], [[multiplier|multipliers]] and [[comparator|comparators]] that do the work. An instruction such as `add rax, rbx` reads two registers out of the file, sends the numbers through an adder and writes the result back, all within the core.\n\nEvery core has its own register file, so a chip with 8 cores has 8 sets. A core that runs two [[thread|threads]] at once (Intel's [[smt|Hyper-Threading]], [[smt|SMT]] on AMD and others) keeps a set per thread.";

const BUILT: &str = "Each bit is a tiny memory cell of a few transistors, like the cells of a cache but with many more ports: wires to read or write it, so that one clock cycle can read two registers and write one for each of several instructions at once. A wide core reads a dozen registers per cycle.\n\nThat is why there are so few. Every extra register and every extra port makes the file bigger, and a bigger file is slower - and the register file must keep up with the fastest part of the core. The register number must also fit in the instruction: 4 bits name 16 registers (x86-64), 5 bits name 32 (AArch64, RISC-V, MIPS).";

const RENAMING: &str = "The [[register-name|names]] in assembly - [[rax]], [[x0]] - are the architectural registers, the ones a program sees. A fast modern core has many more [[physical-register|physical registers]] inside, a couple of hundred integer ones in current Intel, AMD and Apple cores. Every time an instruction writes a register, the core gives the name a fresh physical register (register renaming). Instructions that only happen to reuse a name then no longer wait for each other, and the core can run them out of order, side by side.\n\nA simple in-order core - most microcontrollers, the small Cortex-A55 in many phones - has one physical register per name.";

const DISTANCE: &str = "How long the core waits for a value depends on how far away it is. Rough numbers for a current desktop processor:";

/// Where a value can be, how big that place is, how long reading it takes.
const LEVELS: [(&str, &str, &str); 5] = [
    (
        "Register file",
        "16-32 names (a few hundred physical), per core",
        "within the cycle",
    ),
    ("L1 cache", "32-64 KiB per core", "about 4-5 cycles"),
    ("L2 cache", "1-2 MiB per core", "about 12-15 cycles"),
    (
        "L3 cache",
        "tens of MiB, shared by the cores",
        "about 40-60 cycles",
    ),
    (
        "RAM",
        "gigabytes, outside the chip",
        "about 80-100 ns, several hundred cycles",
    ),
];

/// The questions on /registers: each heading links to its own page
/// (/registers/about/:topic), which holds the content; the overview shows
/// heading and summary.
pub struct RegTopic {
    pub slug: &'static str,
    pub heading: &'static str,
    pub summary: &'static str,
}

pub static TOPICS: [RegTopic; 6] = [
    RegTopic {
        slug: "what",
        heading: "What a register is",
        summary: "A small, named place inside the processor that instructions work on directly.",
    },
    RegTopic {
        slug: "where",
        heading: "Where they are",
        summary: "In each processor core, in the [[register-file|register file]] next to the execution units - not in memory or a cache.",
    },
    RegTopic {
        slug: "diagram",
        heading: "A diagram",
        summary: "The chip, its cores, and where the [[register-file|register file]] sits among the caches and RAM.",
    },
    RegTopic {
        slug: "made-of",
        heading: "What they are made of",
        summary: "[[memory-cell|Memory cells]] with many [[port|ports]] - which is why there are so few registers.",
    },
    RegTopic {
        slug: "renaming",
        heading: "More registers than names",
        summary: "A fast core has hundreds of [[physical-register|physical registers]] behind the few [[register-name|names]] a program sees.",
    },
    RegTopic {
        slug: "near-and-far",
        heading: "Near and far",
        summary: "How long reading a value takes: register, L1, L2, L3 cache, RAM.",
    },
];

/// One of TOPICS on its own page.
#[component]
pub fn RegisterTopicPage(topic: String) -> Element {
    let Some(t) = TOPICS.iter().find(|t| t.slug == topic) else {
        return rsx! { PageNotFound { segments: vec!["registers".into(), "about".into(), topic] } };
    };
    // Text flows in newspaper columns; the diagram takes the full width.
    let cols = "gap-8 md:columns-2 xl:columns-3";
    let body = match t.slug {
        "what" => rsx! {
            div { class: cols, RichText { text: terms::term("register").map_or("", |t| t.body) } }
        },
        "where" => rsx! {
            div { class: cols, RichText { text: WHERE } }
        },
        "diagram" => rsx! { ChipDiagram {} },
        "made-of" => rsx! {
            div { class: cols, RichText { text: BUILT } }
        },
        // The text, then a tile per subtopic that has a page of its own.
        "renaming" => rsx! {
            div { class: cols, RichText { text: RENAMING } }
            TileGrid {
                Tile {
                    title: reg_hierarchy::TITLE,
                    info: plain(reg_hierarchy::INFO),
                    to: Route::RegisterHierarchyPage {},
                    after_title: rsx! { reg_hierarchy::HierarchyDiagramsLink {} },
                    RichText { class: "text-base-content/70", text: reg_hierarchy::SUMMARY }
                }
                Tile {
                    title: reg_levels::TITLE,
                    info: plain(reg_levels::INFO),
                    to: Route::RegisterLevelsPage {},
                    RichText { class: "text-base-content/70", text: reg_levels::SUMMARY }
                }
            }
        },
        _ => rsx! {
            RichText { text: DISTANCE }
            div { class: "overflow-x-auto",
                table { class: "table table-sm",
                    thead {
                        tr {
                            th { class: "text-sm", "Where" }
                            th { class: "text-sm", "Size" }
                            th { class: "text-sm", "Reading takes" }
                        }
                    }
                    tbody {
                        for (place , size , time) in LEVELS {
                            tr { key: "{place}",
                                td { class: "text-sm font-semibold", "{place}" }
                                td { class: "text-sm", "{size}" }
                                td { class: "text-sm", "{time}" }
                            }
                        }
                    }
                }
            }
        },
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::RegistersPage {}, "Registers" }
                " / "
                Link { class: "link link-primary link-hover", to: Route::RegistersBottomUpPage {}, "Bottom-up" }
                " / {t.heading}"
            }
            h1 { class: "text-2xl font-semibold", "{t.heading}" }
            RichText { class: "text-base-content/70", text: t.summary }
            {body}
        }
    }
}

#[component]
pub fn RegistersPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            h1 { class: "text-2xl font-semibold", "Registers" }
            section { class: "flex flex-col gap-2",
                h2 { class: "text-lg font-semibold", "Ways in" }
                RichText {
                    class: "text-base-content/70",
                    text: "Two routes through the same subject: from the software down to the chip, or from the chip up to the program.",
                }
                TileGrid {
                    Tile {
                        title: "Top-down",
                        info: plain(reg_topdown::TOP_DOWN_INFO),
                        to: Route::RegistersTopDownPage {},
                        after_title: rsx! {
                            span { class: "text-sm", reg_topdown::DiagramLink { here: "" } }
                        },
                        RichText { class: "text-base-content/70", text: reg_topdown::TOP_DOWN_SUMMARY }
                    }
                    Tile {
                        title: "Bottom-up",
                        info: plain(reg_topdown::BOTTOM_UP_INFO),
                        to: Route::RegistersBottomUpPage {},
                        after_title: rsx! {
                            span { class: "text-sm", BottomUpDiagramLink {} }
                        },
                        RichText { class: "text-base-content/70", text: reg_topdown::BOTTOM_UP_SUMMARY }
                    }
                }
            }
            section { class: "flex flex-col gap-2",
                h2 { class: "text-lg font-semibold", "Topics" }
                RichText {
                    class: "text-base-content/70",
                    text: "Subjects of their own that both routes rely on: who may use which registers, the names for a register's parts, and the levels a register exists on.",
                }
                TileGrid {
                    Tile {
                        title: "User and Kernel mode",
                        info: plain(reg_topdown::MODES_INFO),
                        to: Route::RegistersModesPage {},
                        RichText { class: "text-base-content/70", text: reg_topdown::MODES_SUMMARY }
                    }
                    Tile {
                        title: reg_hierarchy::TITLE,
                        info: plain(reg_hierarchy::INFO),
                        to: Route::RegisterHierarchyPage {},
                        after_title: rsx! { reg_hierarchy::HierarchyDiagramsLink {} },
                        RichText { class: "text-base-content/70", text: reg_hierarchy::SUMMARY }
                    }
                    Tile {
                        title: reg_levels::TITLE,
                        info: plain(reg_levels::INFO),
                        to: Route::RegisterLevelsPage {},
                        RichText { class: "text-base-content/70", text: reg_levels::SUMMARY }
                    }
                }
            }
            section { class: "flex flex-col gap-2",
                h2 { class: "text-lg font-semibold", "Per processor family" }
                RichText {
                    class: "text-base-content/70",
                    text: "The registers a program can name, family by family: [[general-registers|the general ones]], [[special-registers|the special ones]], and [[vector-registers|those for floating point and vectors]].",
                }
                TileGrid {
                    for f in FAMILIES.iter() {
                        Tile {
                            key: "{f.name}",
                            title: f.name,
                            info: plain(f.info),
                            to: Route::RegisterFamilyPage { family: slug(f.name) },
                            RichText { class: "text-base-content/70", text: f.summary }
                        }
                    }
                }
            }
        }
    }
}

/// "Diagram" beside the Bottom-up tile's title: the chip diagram of the
/// "A diagram" topic, in a modal.
#[component]
fn BottomUpDiagramLink() -> Element {
    rsx! {
        InfoButton {
            title: "Diagram - the chip, its cores and the register file",
            label: "Diagram",
            wide: true,
            ChipDiagram {}
        }
    }
}

/// The chip, its cores, and inside each core the register file beside the
/// execution units; the caches, then RAM outside. Labels are not blue
/// (blue means a link); the register file is set apart by a heavy border.
#[component]
fn ChipDiagram() -> Element {
    // Every block has a visible border of its own, so no level looks like
    // the frame around the one before it; the arrows give the order a value
    // is looked for in, nearest first.
    let block = "rounded border border-base-content/40 bg-base-200 px-2 py-1 text-center text-xs";
    let arrow = "text-center text-lg leading-none text-base-content/60";
    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "rounded-box border-2 border-base-content/40 border-dashed p-2",
                p { class: "mb-2 text-sm font-semibold", "The chip" }
                div { class: "grid grid-cols-2 gap-2",
                    for n in 0..2 {
                        div { key: "{n}", class: "rounded border border-dashed border-base-content/40 p-2",
                            p { class: "mb-1 text-sm font-semibold", "Core {n}" }
                            div { class: "flex flex-col gap-1",
                                div { class: "grid grid-cols-2 gap-1",
                                    div { class: "rounded border-2 border-base-content bg-base-100 px-2 py-1 text-center text-xs font-semibold",
                                        "Register file"
                                    }
                                    div { class: block,
                                        if let Some(t) = terms::term("execution-unit") {
                                            InfoButton { title: t.title, label: "Execution units",
                                                RichText { text: t.body, class: "text-base-content/80" }
                                            }
                                        }
                                    }
                                }
                                p { class: arrow, "\u{2195}" }
                                div { class: block, "L1 cache, this core's" }
                                p { class: arrow, "\u{2195}" }
                                div { class: block, "L2 cache, this core's" }
                            }
                        }
                    }
                }
                p { class: "{arrow} mt-1", "\u{2195}" }
                div { class: block, "L3 cache, shared by the cores" }
            }
            p { class: arrow, "\u{2195}" }
            div { class: block, "RAM, outside the chip" }
            p { class: "text-sm leading-relaxed text-base-content/70",
                "Each box is a separate place, not part of the one below it. The dashed lines are only the outline of a core and of the chip. A value the core needs but does not have in a register is looked for in L1, then L2, then L3, then RAM - each further away and larger than the one before."
            }
        }
    }
}

#[component]
fn Part(heading: String, children: Element) -> Element {
    rsx! {
        section { class: "mb-4 break-inside-avoid",
            h2 { class: "mb-1 text-lg font-semibold", "{heading}" }
            {children}
        }
    }
}

/// One family's registers (/registers/:family): its background, then a
/// section per paragraph of `body`, headed by the word before its colon
/// ("General: ..." becomes "General").
#[component]
pub fn RegisterFamilyPage(family: String) -> Element {
    let Some(f) = FAMILIES.iter().find(|f| slug(f.name) == family) else {
        return rsx! { PageNotFound { segments: vec!["registers".into(), family] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::RegistersPage {}, "Registers" }
                " / {f.name}"
            }
            h1 { class: "text-2xl font-semibold", "{f.name}" }
            RichText { class: "text-base-content/70", text: f.summary }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                Part { heading: "Background", RichText { text: f.info } }
                for (i , para) in f.body.split("\n\n").enumerate() {
                    match para.split_once(": ") {
                        Some((head, text)) if head.len() <= 30 => rsx! {
                            Part { key: "{i}", heading: head, RichText { text } }
                        },
                        _ => rsx! {
                            section { key: "{i}", class: "mb-4 break-inside-avoid", RichText { text: para } }
                        },
                    }
                }
            }
        }
    }
}

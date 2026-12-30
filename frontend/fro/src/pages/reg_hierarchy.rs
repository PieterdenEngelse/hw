//! The register name hierarchy (/registers/hierarchy, a tile on the
//! Registers page and on the renaming page): one register, several names for its parts - rax,
//! eax, ax, ah, al; x0 and w0; the vector registers' widths - what writing a
//! part does to the rest, and why. One topic in parts, so the parts are
//! inline (CLAUDE.md); bit diagrams are markup.
//!
//! From knowledge of the architecture manuals, not checked against them.
//! The write table follows the x86-64 rules (32-bit writes zero-extend, 8-
//! and 16-bit writes merge) that the x86-64 course's programs rely on.
use crate::app::Route;
use crate::components::{RichText, Tile, TileGrid};
use dioxus::prelude::*;
use dioxus_router::Link;

pub const TITLE: &str = "Hierarchy";
pub const SUMMARY: &str = "One register, several names: `rax` holds `eax`, which holds `ax`, which holds `ah` and `al`; `x0` holds `w0`. What each name covers, and what writing it does to the rest.";
pub const INFO: &str = "Why a register has names for its parts, how they nest on x86-64, AArch64 and the other families, what happens to the rest of a register when a part is written, and what that has to do with register renaming.";

const ONE: &str = "A register is one row of bit cells in the [[register-file|register file]]. Many processors give names not only to the whole row but also to parts of it: on x86-64, [[rax]] is all 64 bits, [[x86-parts|eax]] the lower 32, [[x86-parts|ax]] the lower 16, and [[x86-parts|al]] and [[x86-parts|ah]] the two bytes of `ax`. They are not separate registers: write `al` and `rax` has changed too.\n\nThe names nest like boxes in boxes, each one the lower part of the one above: a hierarchy. An instruction picks the size it works in by the name it uses - `add al, 1` adds bytes, `add rax, 1` adds 64-bit numbers - with the same circuits, on the same row.";

const X86: &str = "Every general register has four sizes. For the first four, `rax`, `rbx`, `rcx`, `rdx`, the second byte has a name too: `ah` is bits 8-15 of `rax`. The others have a 64-, 32-, 16- and 8-bit name each: `rsi`, `esi`, `si`, `sil`; `rsp`, `esp`, `sp`, `spl`; `r8`, `r8d`, `r8w`, `r8b`.";

const HISTORY: &str = "The names are layers of history. Intel's 8080 (1974) had 8-bit registers A, B, C, D, E, H, L. The 8086 (1978) made them 16 bits wide and called them `ax`, `bx`, `cx`, `dx` - X for extended - keeping the 8-bit halves as `ah`/`al` (high and low) so that 8080 programs could be translated line by line. `si`, `di`, `bp` and `sp` were new and got no halves.\n\nThe 386 (1985) widened everything to 32 bits and put an E in front: `eax`, extended again. AMD64 (2003) widened to 64 bits with an R in front, added `r8`-`r15`, and gave every register an 8-bit name: `sil`, `dil`, `bpl`, `spl`, `r8b` … - these need a prefix byte (REX) in the instruction, and with that prefix `ah`, `bh`, `ch`, `dh` cannot be named. So one instruction cannot use both `ah` and `sil`.";

const WRITES: &str = "Reading a part is simple: you get those bits. Writing is where the families differ, and x86-64 has two rules side by side. Writing a 32-bit name clears the upper 32 bits. Writing an 8- or 16-bit name leaves every other bit as it was. With `rax` holding `0x1122334455667788`:";

/// (instruction, rax afterwards), starting each time from 0x1122334455667788.
const WRITE_TABLE: [(&str, &str); 5] = [
    ("mov al, 0xAA", "0x11223344556677AA"),
    ("mov ah, 0xAA", "0x112233445566AA88"),
    ("mov ax, 0xAAAA", "0x112233445566AAAA"),
    ("mov eax, 0xAAAAAAAA", "0x00000000AAAAAAAA"),
    ("mov rax, 0xAA", "0x00000000000000AA"),
];

const WHY: &str = "The 32-bit rule is AMD's choice of 2003, and the reason is the core's inside. A fast core gives every written register a fresh physical register - register renaming, the page this one hangs under. If writing `eax` had to keep the old upper half, the new physical register would need the old value too: the instruction would wait for whatever last wrote `rax`, a dependency the program never asked for. Clearing the upper half makes a 32-bit write a complete new value, free to run at once. That is also why `mov eax, 1` is the usual way to put 1 in `rax` - a shorter instruction, the same result.\n\nThe 8- and 16-bit rules were already fixed by 1978 and could not change. Writing `al` therefore has to merge the new byte with the old 56 bits; cores do it with an extra step, or keep the parts apart and merge when the whole register is read. Older Intel cores stalled for several cycles on that (a partial register stall). Compilers avoid it: they load a byte with `movzx eax, byte [...]`, which writes all of `rax`, rather than `mov al, [...]`.";

const VEC_X86: &str = "The vector registers nest the same way, from the top down: [[zmm|zmm0]] (512 bits, AVX-512) holds [[ymm|ymm0]] (256, AVX), which holds [[xmm|xmm0]] (128, SSE). A scalar `float` or `double` lives in the lowest 32 or 64 bits of an `xmm` register.\n\nThe write rules repeat the story. An AVX instruction (VEX or EVEX encoded) that writes `xmm0` clears everything above bit 127, like a 32-bit general write. An old SSE instruction leaves the upper bits alone, like an 8-bit write - so mixing the two makes the core preserve upper halves nobody needs, which costs time; compilers put `vzeroupper` between AVX code and SSE code to say the upper halves are garbage.";

const A64: &str = "AArch64 has only two names per general register: [[x0]] is 64 bits, [[a64-w|w0]] the lower 32. Writing `w0` clears the upper 32 bits - the same rule as `eax`, chosen for the same reason. There are no 8- or 16-bit names at all: bytes and halfwords exist only in memory and in instructions. `ldrb w0, [x1]` loads a byte and zero-fills the rest of the register, `ldrsb` fills with copies of the sign bit; `uxtb` and `sxtb` extend a byte already in a register, and `sxtw x0, w0` turns a signed 32-bit number into a 64-bit one.";

const VEC_A64: &str = "The SIMD and floating-point registers have the deepest hierarchy: [[a64-v|v0]] is 128 bits, and the same register is `q0` (all 128), `d0` (lower 64, a double), `s0` (lower 32, a float), `h0` (lower 16) and `b0` (lower 8). As a vector it is named by its lanes: `v0.2d`, `v0.4s`, `v0.8h`, `v0.16b`.\n\nWriting any of the scalar names clears the rest of the register: `fadd s0, s1, s2` leaves bits 32-127 of `v0` zero. With SVE, [[sve-z|z0]] is the top of the tree - 128 to 2048 bits, its lowest 128 being `v0` - and a NEON or floating-point write clears everything above bit 127.";

const ARM32: &str = "32-bit Arm's floating-point and NEON registers show a different shape: pieces side by side instead of boxes in boxes. [[vfp|q0]] (128 bits) is made of `d0` and `d1`; `d0` (64 bits) is made of `s0` and `s1`. So `s1` is not the lower part of anything - it is the upper half of `d0`, and `d1` is the upper half of `q0`. Writing `s1` changes `d0` and `q0` and nothing else. Only `d0`-`d15` are split into `s` registers; `d16`-`d31` have no 32-bit names.";

const OTHERS: &str = "Most other families name only the whole register; the size lives in the instruction instead. On 64-bit RISC-V, `addw` adds the lower 32 bits and writes the 32-bit result sign-extended to all 64 - the register is always a full value, never half-old. 64-bit MIPS does the same with its 32-bit instructions, and LoongArch with its `.w` ones. s390x goes the other way for its general registers: 32-bit instructions such as `ar` change only the lower half and keep the upper, and some newer instructions work on the upper half alone.\n\nWhere the floating-point and vector registers overlap, the hierarchy returns. On LoongArch `$f0` is the lowest 64 bits of [[la-vr|$vr0]], which is the lowest 128 of [[la-xr|$xr0]]. On s390x `%f0`-`%f15` are the left halves of `%v0`-`%v15`, and on PowerPC `f0`-`f31` the left halves of [[ppc-vs|vs0]]-`vs31`. A RISC-V `f` register 64 bits wide holding a 32-bit float keeps its upper 32 bits all ones (NaN-boxing), so a float read as a double is recognisably not a number.";

const OVERLAP: &str = "Finally, two register sets can be one set under two sets of names. x86's [[mmx|MMX]] registers `mm0`-`mm7` are the lower 64 bits of the eight [[x87|x87]] registers - Intel added them in 1997 without new circuits, so that operating systems that saved the x87 registers on a task switch saved MMX too. The price: a program has to run `emms` before going back to x87 arithmetic.\n\nThe pattern is the same everywhere. A name is a window onto part of a row of bits; widening a register keeps the old windows working; and what a write does to the bits outside its window - clear them, keep them, sign-extend - is a rule of the architecture that a program can rely on, and that core designers pick with renaming in mind.";

/// A hierarchy drawn on its own page, from the Diagrams link of the
/// Hierarchy tile: /registers/hierarchy/diagrams/:slug.
pub struct HierDiagram {
    pub slug: &'static str,
    /// Says what the diagram shows, so the link explains itself.
    pub title: &'static str,
    /// The tile's one-line summary.
    pub summary: &'static str,
    /// RichText under the drawing on its page.
    pub caption: &'static str,
    pub total: u32,
    /// (name, lowest bit, bit after the highest), as for Bits.
    pub rows: &'static [(&'static str, u32, u32)],
}

pub static DIAGRAMS: [HierDiagram; 7] = [
    HierDiagram {
        slug: "x86-64-rax",
        summary: "Five names for one 64-bit register, including ah, the one that does not start at bit 0.",
        title: "x86-64 rax: rax, eax, ax, ah, al",
        caption: "The first four general registers - [[rax]], [[rbx]], [[rcx]], [[rdx]] - have five names: 64, 32 and 16 bits, and the two bytes of the 16-bit part. `ah` is bits 8-15, the only name that does not start at bit 0. Writing `eax` clears bits 32-63; writing `ax`, `ah` or `al` leaves the rest as it was.",
        total: 64,
        rows: &[("rax", 0, 64), ("eax", 0, 32), ("ax", 0, 16), ("ah", 8, 16), ("al", 0, 8)],
    },
    HierDiagram {
        slug: "x86-64-r8",
        summary: "Four names each for the eight registers x86-64 added, without a second-byte name.",
        title: "x86-64 r8 to r15: r8, r8d, r8w, r8b",
        caption: "The eight registers x86-64 added, [[r8-r15|r8 to r15]], have four names each and no name for their second byte. `rsi`, `rdi`, `rsp` and `rbp` follow the same pattern with older names: `rsi`, `esi`, `si`, `sil`. The same write rule: the 32-bit name clears the top half, the smaller ones keep it.",
        total: 64,
        rows: &[("r8", 0, 64), ("r8d", 0, 32), ("r8w", 0, 16), ("r8b", 0, 8)],
    },
    HierDiagram {
        slug: "x86-32-eax",
        summary: "The same tree one level shorter, as 32-bit x86 had it.",
        title: "32-bit x86: eax, ax, ah, al",
        caption: "The same tree one level shorter, as it was before x86-64: [[i386-gp|eax]] is the whole register, `ax` its lower half, `ah` and `al` the two bytes of `ax`. In 32-bit code a write to `ax`, `ah` or `al` keeps the other bits; there is no upper half to clear.",
        total: 32,
        rows: &[("eax", 0, 32), ("ax", 0, 16), ("ah", 8, 16), ("al", 0, 8)],
    },
    HierDiagram {
        slug: "x86-vectors",
        summary: "512, 256 and 128 bits of one vector register: AVX-512, AVX and SSE.",
        title: "x86 vector registers: zmm, ymm, xmm",
        caption: "[[zmm|zmm0]] (512 bits, AVX-512) holds [[ymm|ymm0]] (256, AVX), which holds [[xmm|xmm0]] (128, SSE). A `float` or `double` uses the lowest 32 or 64 bits of `xmm0`. An AVX instruction writing `xmm0` clears everything above bit 127; an old SSE instruction leaves it.",
        total: 512,
        rows: &[("zmm0", 0, 512), ("ymm0", 0, 256), ("xmm0", 0, 128)],
    },
    HierDiagram {
        slug: "aarch64-x-w",
        summary: "Just two names, 64 and 32 bits, and no names for bytes.",
        title: "AArch64 general registers: x0 and w0",
        caption: "Only two names: [[x0]] is 64 bits, [[a64-w|w0]] the lower 32, and writing `w0` clears the upper 32 bits. There are no 8- or 16-bit names; bytes and halfwords are handled by the load, store and extend instructions.",
        total: 64,
        rows: &[("x0", 0, 64), ("w0", 0, 32)],
    },
    HierDiagram {
        slug: "aarch64-vectors",
        summary: "Five scalar names from 128 bits down to 8, all starting at bit 0.",
        title: "AArch64 vector registers: q0, d0, s0, h0, b0",
        caption: "The deepest tree: [[a64-v|v0]] seen as `q0` (128 bits), `d0` (64, a double), `s0` (32, a float), `h0` (16) and `b0` (8), all starting at bit 0. Writing any scalar name clears the rest of the register.",
        total: 128,
        rows: &[("q0", 0, 128), ("d0", 0, 64), ("s0", 0, 32), ("h0", 0, 16), ("b0", 0, 8)],
    },
    HierDiagram {
        slug: "arm32-vfp",
        summary: "Halves side by side instead of boxes in boxes.",
        title: "32-bit Arm floating point: q0, d0 and d1, s0 and s1",
        caption: "Pieces side by side instead of boxes in boxes: [[vfp|q0]] is `d1` and `d0`, and `d0` is `s1` and `s0`. So `s1` is the upper half of `d0`, and `d1` the upper half of `q0`; writing `s1` changes `d0` and `q0` and nothing else. Only `d0`-`d15` have `s` names.",
        total: 128,
        rows: &[("q0", 0, 128), ("d1", 64, 128), ("d0", 0, 64), ("s1", 32, 64), ("s0", 0, 32)],
    },
];

/// The "Diagrams" link beside the Hierarchy tile's title.
#[component]
pub fn HierarchyDiagramsLink() -> Element {
    rsx! {
        span { class: "text-sm",
            Link {
                class: "link link-primary link-hover",
                to: Route::RegisterHierarchyDiagramsPage {},
                "Diagrams"
            }
        }
    }
}

fn crumb(tail: Element) -> Element {
    rsx! {
        div { class: "text-sm",
            Link { class: "link link-primary link-hover", to: Route::RegistersPage {}, "Registers" }
            " / "
            Link { class: "link link-primary link-hover", to: Route::RegisterHierarchyPage {}, "{TITLE}" }
            {tail}
        }
    }
}

/// A tile per diagram, each opening its own page.
#[component]
pub fn RegisterHierarchyDiagramsPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            {crumb(rsx! { " / Diagrams" })}
            h1 { class: "text-2xl font-semibold", "Hierarchy diagrams" }
            p { class: "text-sm leading-relaxed text-base-content/70",
                "One register drawn as a bar, high bits on the left, and under it each of its names as the stretch of bits it covers - one diagram per register family."
            }
            TileGrid {
                for d in DIAGRAMS.iter() {
                    Tile {
                        key: "{d.slug}",
                        title: d.title,
                        info: format!("A {}-bit register and the bits each of its names covers.", d.total),
                        to: Route::RegisterHierarchyDiagramPage {
                            diagram: d.slug.to_string(),
                        },
                        p { class: "text-sm leading-relaxed text-base-content/70", "{d.summary}" }
                    }
                }
            }
        }
    }
}

/// One diagram, large, with what it shows.
#[component]
pub fn RegisterHierarchyDiagramPage(diagram: String) -> Element {
    let Some(d) = DIAGRAMS.iter().find(|d| d.slug == diagram) else {
        return rsx! {
            crate::pages::PageNotFound {
                segments: vec!["registers".into(), "hierarchy".into(), "diagrams".into(), diagram],
            }
        };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            {
                crumb(rsx! {
                    " / "
                    Link {
                        class: "link link-primary link-hover",
                        to: Route::RegisterHierarchyDiagramsPage {},
                        "Diagrams"
                    }
                    " / {d.title}"
                })
            }
            h1 { class: "text-2xl font-semibold", "{d.title}" }
            Bits { total: d.total, rows: d.rows.to_vec() }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                RichText { text: d.caption }
            }
        }
    }
}

/// One register drawn as a bar, its names as blocks under it: (name,
/// lowest bit, bit after the highest). High bits on the left, as numbers
/// are written. Blocks are grey: blue means a link.
#[component]
fn Bits(total: u32, rows: Vec<(&'static str, u32, u32)>) -> Element {
    rsx! {
        div { class: "mb-4 flex break-inside-avoid flex-col gap-1",
            for (name , lo , hi) in rows {
                div { key: "{name}", class: "flex items-center gap-2",
                    span { class: "w-24 shrink-0 font-mono text-xs",
                        "{name} "
                        span { class: "text-base-content/60", "{hi - 1}-{lo}" }
                    }
                    div { class: "relative h-5 flex-1 rounded bg-base-200",
                        div {
                            class: "absolute inset-y-0 rounded border border-base-content/40 bg-base-300",
                            style: "left: {(total - hi) as f32 * 100.0 / total as f32}%; width: {(hi - lo) as f32 * 100.0 / total as f32}%",
                        }
                    }
                }
            }
        }
    }
}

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
pub fn RegisterHierarchyPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::RegistersPage {}, "Registers" }
                " / {TITLE}"
            }
            h1 { class: "text-2xl font-semibold", "{TITLE}" }
            RichText { class: "text-base-content/70", text: SUMMARY }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                Part { heading: "One register, several names",
                    RichText { text: ONE }
                }
                Part { heading: "x86-64: four sizes of one register",
                    Bits {
                        total: 64,
                        rows: vec![("rax", 0, 64), ("eax", 0, 32), ("ax", 0, 16), ("ah", 8, 16), ("al", 0, 8)],
                    }
                    RichText { text: X86 }
                }
                Part { heading: "Where the names come from",
                    RichText { text: HISTORY }
                }
                Part { heading: "Writing a part: cleared or kept",
                    RichText { text: WRITES, class: "mb-2" }
                    div { class: "mb-4 overflow-x-auto break-inside-avoid",
                        table { class: "table table-sm",
                            thead {
                                tr {
                                    th { class: "text-sm", "Instruction" }
                                    th { class: "text-sm", "rax afterwards" }
                                }
                            }
                            tbody {
                                for (ins , after) in WRITE_TABLE {
                                    tr { key: "{ins}",
                                        td { class: "font-mono text-xs", "{ins}" }
                                        td { class: "font-mono text-xs", "{after}" }
                                    }
                                }
                            }
                        }
                    }
                }
                Part { heading: "Why 32 bits clear the top",
                    RichText { text: WHY }
                }
                Part { heading: "x86 vectors: zmm, ymm, xmm",
                    Bits {
                        total: 512,
                        rows: vec![("zmm0", 0, 512), ("ymm0", 0, 256), ("xmm0", 0, 128)],
                    }
                    RichText { text: VEC_X86 }
                }
                Part { heading: "AArch64: x and w",
                    Bits { total: 64, rows: vec![("x0", 0, 64), ("w0", 0, 32)] }
                    RichText { text: A64 }
                }
                Part { heading: "AArch64 vectors: q, d, s, h, b",
                    Bits {
                        total: 128,
                        rows: vec![("q0", 0, 128), ("d0", 0, 64), ("s0", 0, 32), ("h0", 0, 16), ("b0", 0, 8)],
                    }
                    RichText { text: VEC_A64 }
                }
                Part { heading: "Arm 32-bit: pieces side by side",
                    Bits {
                        total: 128,
                        rows: vec![("q0", 0, 128), ("d1", 64, 128), ("d0", 0, 64), ("s1", 32, 64), ("s0", 0, 32)],
                    }
                    RichText { text: ARM32 }
                }
                Part { heading: "Families without part names",
                    RichText { text: OTHERS }
                }
                Part { heading: "Two sets, one set of bits",
                    RichText { text: OVERLAP }
                }
            }
        }
    }
}

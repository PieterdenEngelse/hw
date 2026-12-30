//! The Processor page (/processor, the header's first link): the parts of a
//! processor, a tile each, whose title opens its own page
//! (/processor/:topic) - or, for registers, the Registers page. A topic's
//! text is the matching term from course/terms.rs, so the lesson links and
//! these pages say the same thing.
use crate::app::Route;
use crate::components::{plain, RichText, Tile, TileGrid, NOTE_CLASS};
use crate::course::terms;
use crate::pages::proc_flow::ProcessorDiagramLink;
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

pub struct Part {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
    /// What the page holds, in order. One topic: its text on the page.
    /// Several: a tile each, opening /processor/:part/:topic (CLAUDE.md: a
    /// page that gathers separate topics gets tiles).
    pub topics: &'static [Topic],
}

/// A term from course/terms.rs as a topic: its tile's title, summary and
/// info; the term's body is the topic's page.
pub struct Topic {
    pub key: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
}

/// A tile on a topic's page, opening /processor/:part/:topic/:sub: a
/// subject that belongs under that topic. Its page is the term `key`.
pub struct SubTopic {
    pub part: &'static str,
    pub topic: &'static str,
    pub slug: &'static str,
    pub key: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
}

pub static SUBTOPICS: [SubTopic; 1] = [SubTopic {
    part: "paging",
    topic: "paging",
    slug: "rights",
    key: "page-rights",
    title: "Rights",
    summary: "Who may read, write or run a page: set by the kernel, stored in the page table, checked by the processor on every access.",
    info: "Where page rights come from (the program file, mmap, mprotect), the bits that hold them on x86-64 and AArch64, how a violation is handled, and the newer protections.",
}];

const fn one(key: &'static str) -> Topic {
    Topic {
        key,
        title: "",
        summary: "",
        info: "",
    }
}

/// The tiles in order; `registers` links to /registers instead of a page here.
pub static PARTS: [Part; 8] = [
    Part {
        slug: "chip",
        title: "Chip and package or chiplets and clusters",
        summary: "What a processor is built from - one chip or several chiplets in a package - and which of its cores are near each other.",
        info: "The physical side: chips (dies), chiplets and the package they sit in. The logical side: core clusters that share a cache, and NUMA nodes with memory of their own.",
        topics: &[
            Topic {
                key: "chip",
                title: "Chip and package",
                summary: "The physical side: chips (dies) in a package, and processors built from several chiplets.",
                info: "What a chip is, how a package holds one or several, what a chiplet is and why AMD and Intel build processors from them.",
            },
            Topic {
                key: "cluster",
                title: "Core clusters and NUMA",
                summary: "The logical side: which cores share a cache, and which memory is near which processor.",
                info: "Core clusters (AMD's CCX, Arm and Intel clusters) and NUMA nodes, why they matter to a program, and how to see them on Linux and Windows.",
            },
        ],
    },
    Part {
        slug: "cores",
        title: "Cores",
        summary: "The part of a processor that runs a program; a processor has several, on one [[chip]] or spread over a few.",
        info: "What a core is and what it has of its own: registers, execution units, the first caches - and why processor and chip are not the same thing.",
        topics: &[one("core")],
    },
    Part {
        slug: "registers",
        title: "Registers",
        summary: "The few named places inside a core that instructions work on, family by family.",
        info: "What registers are, where they are and what they are made of, and every processor family's registers.",
        topics: &[],
    },
    Part {
        slug: "execution-units",
        title: "Execution units",
        summary: "The circuits that do the work: adding, multiplying, comparing, loading and storing.",
        info: "The parts of a core that carry out instructions, and the adder, multiplier and comparator among them.",
        topics: &[
            Topic {
                key: "execution-unit",
                title: "Execution units",
                summary: "The circuits in a core that carry out instructions, and how many of them work at once.",
                info: "Integer, floating-point, vector, load and store units: what each does and how a core keeps several busy.",
            },
            Topic {
                key: "adder",
                title: "Adder",
                summary: "Adds two binary numbers within one clock cycle, and notes the carry.",
                info: "How a circuit adds, bit by bit with a carry, and what it reports besides the sum.",
            },
            Topic {
                key: "multiplier",
                title: "Multiplier",
                summary: "Multiplies with a tree of adders - larger and slower than an adder.",
                info: "How multiplication is built from additions, and why it takes a few cycles.",
            },
            Topic {
                key: "comparator",
                title: "Comparator",
                summary: "Compares two numbers by subtracting and keeping only the flags.",
                info: "Why a comparison is a subtraction, and how `cmp` and a conditional branch work together.",
            },
        ],
    },
    Part {
        slug: "caches",
        title: "Caches",
        summary: "Copies of memory on the chip, close to the cores, so most reads need not wait for RAM.",
        info: "L1, L2 and L3: how big they are, which core they belong to, and how long reading takes.",
        topics: &[
            Topic {
                key: "cache",
                title: "Caches",
                summary: "L1, L2 and L3: how big they are, which core they belong to, and why the nearest copy wins.",
                info: "What a cache is, the three levels and their sizes, and what happens on the way from an address to RAM.",
            },
            Topic {
                key: "cache-lookup",
                title: "How a read finds its copy",
                summary: "A program only gives an address: how the cache splits it, finds the line, and what a miss, a write or another core does.",
                info: "One load followed step by step: translation, tag, set and byte, the lookup in L1, a miss down to RAM, writes, coherence between cores, prefetching, and how to see your processor's caches.",
            },
        ],
    },
    Part {
        slug: "memory",
        title: "Memory",
        summary: "RAM, outside the processor: where programs and data live, every byte at an address.",
        info: "Main memory as the processor sees it: addresses, and why it is far away.",
        topics: &[one("memory")],
    },
    Part {
        slug: "paging",
        title: "Paging",
        summary: "How every address a program uses is translated, page by page, to a place in RAM - and what happens when that fails.",
        info: "Virtual and physical addresses, the page tables that map one to the other, the TLB that caches the translations, page faults, and segmentation, the older way.",
        topics: &[
            Topic {
                key: "paging",
                title: "Paging",
                summary: "Virtual addresses, translated on every access: what happens between `mov rax, [rbx]` and the value in `rax`.",
                info: "Why programs see virtual addresses, and each step of a load or store from the address to the register.",
            },
            Topic {
                key: "page-table",
                title: "Page tables",
                summary: "The kernel's map from virtual pages to physical ones, with each page's rights.",
                info: "What a page table entry holds, the tree of tables on x86-64 and AArch64, and the register that points at it.",
            },
            Topic {
                key: "tlb",
                title: "TLB",
                summary: "The processor's small cache of recent translations, so most accesses need no table walk.",
                info: "How big the TLB is, what happens on a miss, huge pages, and what a process switch does to it.",
            },
            Topic {
                key: "page-fault",
                title: "Page faults",
                summary: "An access the page tables do not allow: usually fixed by the kernel unnoticed, sometimes a segmentation fault.",
                info: "The normal page faults - loading, first touch, copy-on-write, swap - and the one that ends a program.",
            },
            Topic {
                key: "swap",
                title: "Swapping",
                summary: "When RAM runs full, pages go out to disk or compressed memory, and come back on a page fault.",
                info: "How the kernel moves pages out of RAM and back, what that costs, thrashing, and how swap is set up on each Linux distribution and on Windows.",
            },
            Topic {
                key: "segmentation",
                title: "Segmentation",
                summary: "The older way of dividing memory, and where the segmentation fault got its name.",
                info: "Segments on the 8086 and 386, what is left of them on x86-64 (fs, gs), and why paging replaced them.",
            },
        ],
    },
    Part {
        slug: "threads",
        title: "Threads and SMT",
        summary: "Streams of instructions, each with its own registers - and two of them sharing one core.",
        info: "What a thread is, and how simultaneous multithreading (Hyper-Threading) runs two on one core.",
        topics: &[
            Topic {
                key: "thread",
                title: "Threads",
                summary: "One stream of instructions, with its own registers and stack.",
                info: "What a thread is, and how a program's threads run on different cores and share its memory.",
            },
            Topic {
                key: "smt",
                title: "SMT and Hyper-Threading",
                summary: "Two threads on one core, each with its own registers, sharing the execution units.",
                info: "How simultaneous multithreading (Intel's Hyper-Threading) works, and what it gains.",
            },
        ],
    },
];

fn route(p: &Part) -> Route {
    if p.slug == "registers" {
        Route::RegistersPage {}
    } else {
        Route::ProcessorPartPage {
            part: p.slug.to_string(),
        }
    }
}

#[component]
pub fn ProcessorPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            h1 { class: "text-2xl font-semibold", "Processor" }
            p { class: NOTE_CLASS,
                "What the processor that runs a program is made of, part by part - what an assembly instruction actually sets in motion."
            }
            TileGrid {
                for p in PARTS.iter() {
                    Tile {
                        key: "{p.slug}",
                        title: p.title,
                        info: plain(p.info),
                        to: route(p),
                        after_title: rsx! {
                            span { class: "text-sm", ProcessorDiagramLink { here: p.slug } }
                        },
                        RichText { class: "text-base-content/70", text: p.summary }
                    }
                }
            }
        }
    }
}

/// One part on its own page: a single topic's text in newspaper columns,
/// or a tile per topic when the part gathers several.
#[component]
pub fn ProcessorPartPage(part: String) -> Element {
    let Some(p) = PARTS
        .iter()
        .find(|p| p.slug == part && !p.topics.is_empty())
    else {
        return rsx! { PageNotFound { segments: vec!["processor".into(), part] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::ProcessorPage {}, "Processor" }
                " / {p.title}"
            }
            div { class: "flex flex-wrap items-baseline gap-x-4",
                h1 { class: "text-2xl font-semibold", "{p.title}" }
                span { class: "text-base", ProcessorDiagramLink { here: p.slug } }
            }
            RichText { class: "text-base-content/70", text: p.summary }
            if let [t] = p.topics {
                if let Some(term) = terms::term(t.key) {
                    div { class: "gap-8 md:columns-2 xl:columns-3", RichText { class: "mb-3", text: term.body } }
                }
            } else {
                TileGrid {
                    for t in p.topics.iter() {
                        Tile {
                            key: "{t.key}",
                            title: t.title,
                            info: plain(t.info),
                            to: Route::ProcessorTopicPage {
                                part: p.slug.to_string(),
                                topic: t.key.to_string(),
                            },
                            RichText { class: "text-base-content/70", text: t.summary }
                        }
                    }
                }
            }
        }
    }
}

/// One topic of a part that gathers several (/processor/:part/:topic).
#[component]
pub fn ProcessorTopicPage(part: String, topic: String) -> Element {
    let found = PARTS
        .iter()
        .find(|p| p.slug == part && p.topics.len() > 1)
        .and_then(|p| p.topics.iter().find(|t| t.key == topic).map(|t| (p, t)));
    let Some((p, t, term)) = found.and_then(|(p, t)| terms::term(t.key).map(|term| (p, t, term)))
    else {
        return rsx! { PageNotFound { segments: vec!["processor".into(), part, topic] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::ProcessorPage {}, "Processor" }
                " / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::ProcessorPartPage {
                        part: p.slug.to_string(),
                    },
                    "{p.title}"
                }
                " / {t.title}"
            }
            h1 { class: "text-2xl font-semibold", "{t.title}" }
            RichText { class: "text-base-content/70", text: t.summary }
            div { class: "gap-8 md:columns-2 xl:columns-3", RichText { class: "mb-3", text: term.body } }
            TileGrid {
                for st in SUBTOPICS.iter().filter(|st| st.part == p.slug && st.topic == t.key) {
                    Tile {
                        key: "{st.slug}",
                        title: st.title,
                        info: plain(st.info),
                        to: Route::ProcessorSubTopicPage {
                            part: st.part.to_string(),
                            topic: st.topic.to_string(),
                            sub: st.slug.to_string(),
                        },
                        RichText { class: "text-base-content/70", text: st.summary }
                    }
                }
            }
        }
    }
}

/// A SUBTOPICS entry on its own page, under its topic.
#[component]
pub fn ProcessorSubTopicPage(part: String, topic: String, sub: String) -> Element {
    let found = SUBTOPICS
        .iter()
        .find(|st| st.part == part && st.topic == topic && st.slug == sub)
        .and_then(|st| {
            let p = PARTS.iter().find(|p| p.slug == st.part)?;
            let t = p.topics.iter().find(|t| t.key == st.topic)?;
            Some((p, t, st, terms::term(st.key)?))
        });
    let Some((p, t, st, term)) = found else {
        return rsx! { PageNotFound { segments: vec!["processor".into(), part, topic, sub] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::ProcessorPage {}, "Processor" }
                " / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::ProcessorPartPage {
                        part: p.slug.to_string(),
                    },
                    "{p.title}"
                }
                " / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::ProcessorTopicPage {
                        part: p.slug.to_string(),
                        topic: t.key.to_string(),
                    },
                    "{t.title}"
                }
                " / {st.title}"
            }
            h1 { class: "text-2xl font-semibold", "{st.title}" }
            RichText { class: "text-base-content/70", text: st.summary }
            div { class: "gap-8 md:columns-2 xl:columns-3", RichText { class: "mb-3", text: term.body } }
        }
    }
}

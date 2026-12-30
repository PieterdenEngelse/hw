//! ISAs: what an instruction set architecture is, and the eight axes along
//! which ISAs are classified. The Assem page's first tile opens /assem/isas,
//! a tile per axis; each axis title opens /assem/isas/:axis with its text.
use crate::app::Route;
use crate::components::{plain, RichText, Tile, TileGrid, NOTE_CLASS};
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

pub struct Axis {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    info: &'static str,
    /// The axis page, RichText: paragraphs split on a blank line.
    body: &'static str,
}

pub const INFO: &str = "An instruction set architecture (ISA) is the contract between software and processor: the instructions, registers and machine-code encoding a processor understands. x86-64 and AArch64 are ISAs; NASM, GNU as and MASM are assemblers, programs that turn assembly text into an ISA's machine code.\n\nISAs are classified along eight independent axes, each with its own page.";

pub const SUMMARY: &str =
    "What an instruction set architecture is, and the eight axes ISAs are classified by.";

pub static AXES: [Axis; 8] = [
    Axis {
        slug: "design",
        title: "Design approach",
        summary: "How much one instruction does: CISC, RISC or VLIW/EPIC.",
        info: "CISC: many instructions, some doing several steps. RISC: few, simple ones. VLIW/EPIC: the compiler bundles parallel work.",
        body: "An ISA's design approach says how much work one instruction does.\n\nCISC (complex instruction set computer): many instructions, some doing several steps at once. On x86-64, `add [rbx], eax` reads memory, adds and writes the result back in one instruction, and `rep movsb` copies a whole block. CISC grew in the 1970s, when memory was small and expensive and dense code saved it.\n\nRISC (reduced instruction set computer): fewer, simpler instructions that each do one step, so the processor can be simpler and run them quickly in a pipeline. The same addition on AArch64 takes three instructions: `ldr w1, [x0]`, `add w1, w1, w2`, `str w1, [x0]`. ARM, RISC-V, MIPS, POWER and SPARC are RISC.\n\nVLIW / EPIC (very long instruction word / explicitly parallel instruction computing): the compiler, not the processor, decides which operations run at the same time and packs them into one wide instruction bundle. Intel's Itanium (IA-64) was EPIC and is discontinued; VLIW lives on in signal processors such as Qualcomm Hexagon and TI C6000.\n\nThe line has blurred: x86-64 processors split each instruction into simple RISC-like micro-operations inside, and AArch64 has instructions that do more than one step (`ldp` loads two registers at once). The label still says how the ISA presents itself to the assembly programmer.\n\nx86-64: CISC. AArch64: RISC.",
    },
    Axis {
        slug: "operands",
        title: "Where operands live",
        summary: "Stack, accumulator, register-memory or load-store: where an instruction finds its operands.",
        info: "Stack: operands on a stack. Accumulator: one fixed register. Register-memory: memory as an operand. Load-store: registers only.",
        body: "This axis says where an instruction may take its operands from: a stack, one special register, any register, or memory.\n\nStack: instructions take their operands from the top of a stack and push the result back; `add` has no operands at all. The JVM's bytecode, WebAssembly and the old x87 floating-point unit work this way.\n\nAccumulator: one register, the accumulator, is always one operand and the result; the other comes from memory. Early 8-bit processors worked like this: the 6502's `adc` always adds to its register A.\n\nRegister-memory: operands are registers, but one of them may be a memory address instead, so an instruction can compute with memory directly. On x86-64, `add rax, [rbx]` adds the value at the address in `rbx` to `rax`.\n\nLoad-store (also register-register): only load and store instructions touch memory; every computation works on registers. AArch64 has no add that reads memory: first `ldr x1, [x2]`, then `add x0, x0, x1`. Every RISC ISA is load-store, and they make up for it with many registers: AArch64 has 31 general-purpose registers, x86-64 16 (32 with Intel's APX extension).\n\nx86-64: register-memory. AArch64: load-store.",
    },
    Axis {
        slug: "length",
        title: "Instruction length",
        summary: "Variable or fixed: how many bytes one instruction takes.",
        info: "Variable: instructions differ in size (x86-64: 1 to 15 bytes). Fixed: all the same size (AArch64: 4 bytes).",
        body: "This axis says how many bytes one instruction takes in machine code.\n\nVariable length: instructions differ in size. On x86-64 an instruction is 1 to 15 bytes: `ret` is one byte (`C3`), while `mov rax, 0x1122334455667788` is ten (`48 B8` and the eight bytes of the number). Prefixes, an opcode, operand bytes, a displacement and an immediate value are added as needed. The code is dense, but the processor cannot know where the next instruction starts until it has decoded the current one, and a disassembler that starts at a wrong byte reads nonsense.\n\nFixed length: every instruction has the same size. On AArch64 each is 4 bytes, so the processor can decode several at once and the next one is always 4 bytes further. The price: a full 64-bit number does not fit in one instruction. Loading one takes up to four (`movz` and three `movk`, 16 bits each), or a load from memory (`ldr x0, =value` in GNU as).\n\nIn between, some ISAs have two sizes: ARM's T32 (Thumb-2) mixes 2- and 4-byte instructions, and RISC-V's C extension adds 2-byte forms to the 4-byte ones.\n\nx86-64: variable, 1 to 15 bytes. AArch64: fixed, 4 bytes.",
    },
    Axis {
        slug: "width",
        title: "Width",
        summary: "8-, 16-, 32- or 64-bit: the size of the registers and addresses.",
        info: "The size of the general-purpose registers and of addresses. This is what \"64-bit\" means. x86-64 and AArch64 are both 64-bit.",
        body: "An ISA's width is the size of its general-purpose registers and of its addresses - what \"64-bit\" means. An n-bit ISA computes with n-bit numbers in one instruction and uses n-bit addresses.\n\n8-bit: Intel 8080, 6502 (both with 16-bit addresses). 16-bit: Intel 8086. 32-bit: IA-32 (i386), ARM's A32, RV32. 64-bit: x86-64, AArch64, RV64.\n\nA 32-bit address reaches 4 GiB of memory; a 64-bit one far more than any machine has. Today's x86-64 and AArch64 processors use 48 bits of a virtual address (256 TiB), some 52 or 57.\n\nSmaller sizes stay reachable. On x86-64, `rax` is 64 bits, `eax` its low 32, `ax` its low 16 and `al` its low 8; on AArch64, `x0` is 64 bits and `w0` its low 32. On both, writing a 32-bit register clears the upper 32 bits; on x86-64, writing a 16- or 8-bit register leaves the rest unchanged.\n\nA 64-bit ISA can often run the older width's programs: x86-64 processors run 32-bit x86 code. AArch64 processors could run 32-bit ARM code, but many recent ones (Apple's, newer Arm cores) no longer can.\n\nx86-64: 64-bit. AArch64: 64-bit.",
    },
    Axis {
        slug: "family",
        title: "Family and lineage",
        summary: "x86, ARM, RISC-V, MIPS, POWER, SPARC: which line of ISAs it belongs to.",
        info: "ISAs come in families, each member extending an older one: x86 (8086 to x86-64), ARM (A32, T32, A64), RISC-V and others.",
        body: "ISAs come in families: each newer member extends an older one, often so that old programs keep running.\n\nx86: Intel 8086 (16-bit, 1978), then IA-32 (32-bit, the 80386, 1985), then x86-64 (64-bit, designed by AMD, first processors 2003). Intel calls x86-64 Intel 64; Linux distributions say amd64 or x86_64, Windows x64. Each step still runs the earlier code.\n\nARM: A32 (the classic 32-bit ARM), T32 (Thumb, compact forms of it), and A64, the 64-bit instruction set introduced with ARMv8 (2011). Strictly, AArch64 is the 64-bit execution state and A64 its instruction set; the two names are used for each other. A64 is a new design, not an extension of A32.\n\nRISC-V: an open ISA started at UC Berkeley in 2010: a small base (RV32I, RV64I) plus extensions named by letter - M multiply, A atomics, F and D floating point, C compressed, V vector.\n\nOthers: MIPS (its owner moved to RISC-V), POWER and PowerPC (IBM), SPARC (Sun, then Oracle), and IBM's mainframe z/Architecture.\n\nThe family decides which assemblers fit: NASM, MASM and FASM handle only x86; GNU as handles all of these families, in a separate build per family (for example `aarch64-linux-gnu-as`).\n\nx86-64: x86 family. AArch64: ARM family.",
    },
    Axis {
        slug: "licensing",
        title: "Licensing",
        summary: "Proprietary, licensable or open: who may build processors for it.",
        info: "Proprietary: only the owners build it (x86). Licensable: anyone who pays (ARM). Open: free to implement (RISC-V).",
        body: "This axis says who may build processors that run the ISA.\n\nProprietary: x86 belongs to Intel, with AMD owning the 64-bit extension; through licences with each other they are in practice the only makers of x86 processors (plus VIA and Zhaoxin under older licences).\n\nLicensable: Arm Ltd. designs the ISA and sells licences - either to use its finished processor designs (the Cortex cores) or, with an architecture licence, to design one's own cores, as Apple, Qualcomm and Ampere do.\n\nOpen: the RISC-V specification, kept by RISC-V International, may be implemented without a licence fee; a particular core design can still be proprietary or open-source.\n\nLicensing decides which processors exist and who makes them, not the assembly you write: the instructions are the same whoever made the chip.\n\nx86-64: proprietary. AArch64: licensed by Arm.",
    },
    Axis {
        slug: "byte-order",
        title: "Byte order",
        summary: "Little-endian, big-endian or switchable: the order of a number's bytes in memory.",
        info: "Little-endian: the lowest byte first (x86-64). Big-endian: the highest byte first. AArch64 can do both, little in practice.",
        body: "Byte order (endianness) is the order in which the bytes of a number larger than one byte lie in memory.\n\nLittle-endian: the least significant byte first, at the lowest address. The 32-bit number `0x11223344` stored at address 100 is `44 33 22 11` at addresses 100 to 103. x86-64 is always little-endian.\n\nBig-endian: the most significant byte first: `11 22 33 44`. Network protocols use it (\"network byte order\"), as did SPARC, older POWER and the Motorola 68000.\n\nSwitchable (bi-endian): the ISA allows both and the system chooses. AArch64 can run big-endian, but Linux, Windows and macOS on it all run little-endian. POWER on Linux also moved to little-endian (ppc64le).\n\nIt shows in assembly when you look at memory byte by byte - a debugger's dump, `.byte` data next to `.word` data - or read binary data written in the other order. x86-64 has `bswap` and AArch64 `rev` to reverse the bytes of a register.\n\nx86-64: little-endian. AArch64: switchable, little-endian in practice.",
    },
    Axis {
        slug: "extensions",
        title: "Extensions",
        summary: "Optional instruction groups on top of the base ISA: SIMD, cryptography, vectors.",
        info: "Optional instruction groups a processor may have: SSE, AVX, AVX-512 on x86-64; NEON, SVE, crypto on AArch64.",
        body: "Extensions are optional groups of instructions added to a base ISA; a processor has some of them, not necessarily all.\n\nx86-64: SSE up to SSE4.2 (128-bit SIMD - one instruction on several numbers at once; SSE2 is on every x86-64 processor), AVX and AVX2 (256-bit), AVX-512 (512-bit, on some processors), AES-NI and SHA (cryptography), BMI (bit manipulation).\n\nAArch64: NEON, also called Advanced SIMD (128-bit, on every general-purpose AArch64 processor), SVE and SVE2 (vectors whose length the processor chooses, 128 to 2048 bits), the crypto extensions (AES, SHA), LSE (atomic instructions).\n\nRISC-V writes its extensions as letters after the base: RV64GC is RV64I with the general set G (M, A, F, D and two small ones) and C.\n\nA program that uses an extension the processor lacks stops with an illegal-instruction error (SIGILL on Linux, STATUS_ILLEGAL_INSTRUCTION on Windows). So a program checks first: with `cpuid` on x86-64; on AArch64 Linux shows the ID registers as `HWCAP` flags and in /proc/cpuinfo, and Windows answers `IsProcessorFeaturePresent`. GNU as for AArch64 accepts an extension's instructions only when told the target, for example `-march=armv8-a+sve`.\n\nx86-64: SSE, AVX, AVX-512 and more. AArch64: NEON, SVE, crypto and more.",
    },
];

/// On the Assem page: title, info and summary; the axes are on the page its
/// title opens.
#[component]
pub fn IsasTile() -> Element {
    rsx! {
        Tile { title: "ISAs", info: INFO, to: Route::IsasPage {},
            p { class: NOTE_CLASS, "{SUMMARY}" }
        }
    }
}

/// /assem/isas: a tile per axis.
#[component]
pub fn IsasPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / ISAs"
            }
            h1 { class: "text-2xl font-semibold", "ISAs" }
            div { class: "gap-8 md:columns-2", RichText { text: INFO } }
            TileGrid {
                for a in AXES.iter() {
                    Tile {
                        key: "{a.slug}",
                        title: a.title,
                        info: plain(a.info),
                        to: Route::IsaAxisPage { axis: a.slug.to_string() },
                        p { class: NOTE_CLASS, "{a.summary}" }
                    }
                }
            }
        }
    }
}

/// /assem/isas/:axis: one axis, its text in newspaper columns.
#[component]
pub fn IsaAxisPage(axis: String) -> Element {
    let Some(a) = AXES.iter().find(|a| a.slug == axis) else {
        return rsx! { PageNotFound { segments: vec!["assem".into(), "isas".into(), axis] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / "
                Link { class: "link link-primary link-hover", to: Route::IsasPage {}, "ISAs" }
                " / {a.title}"
            }
            h1 { class: "text-2xl font-semibold", "{a.title}" }
            p { class: NOTE_CLASS, "{a.summary}" }
            div { class: "gap-8 md:columns-2 xl:columns-3", RichText { class: "mb-3", text: a.body } }
        }
    }
}

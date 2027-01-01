//! Sub-pages of a simulator's page: `SimTiles` puts a tile per sub-page on
//! /assem/simulators/:name (CPUlator: Registers, Systems), each title opening its
//! own page. /assem/simulators/cpulator/registers explains the registers
//! CPUlator shows for its Nios II system; .../systems its Architecture and
//! System lists.
use crate::app::Route;
use crate::components::{RichText, Tile, TileGrid, NOTE_CLASS};
use dioxus::prelude::*;
use dioxus_router::Link;

const SUMMARY: &str =
    "Every register CPUlator's Nios II system shows: pc, r0 to r31 and the control registers.";

const INFO: &str = "What each register in CPUlator's Registers panel does when the Nios II system is chosen: the program counter, the 32 general-purpose registers with their roles in the calling convention, and the control registers for interrupts.";

const INTRO: &str = "CPUlator's Nios II system (`cpulator.01xz.net/?sys=nios`) shows these registers in its Registers panel. Nios II is Intel's (formerly Altera's) 32-bit RISC soft processor for its FPGAs. All values are 0 until a program is loaded and run.\n\n{{pc}}, the program counter, holds the address of the next instruction. Nios II instructions are always 4 bytes, so it moves on by 4 after each one, unless a branch, call or jump changes it.";

/// (register, other name, role), in CPUlator's order.
const GENERAL: [(&str, &str, &str); 14] = [
    ("r0", "zero", "Always 0; writing to it does nothing. `mov r4, r5` is really `add r4, r5, r0`."),
    ("r1", "at", "Assembler temporary: the assembler uses it to build pseudo-instructions (`movia` and others), so leave it alone."),
    ("r2-r3", "", "The return value of a function: r2, plus r3 for 64-bit results."),
    ("r4-r7", "", "The first four arguments of a function; further arguments go on the stack."),
    ("r8-r15", "", "Caller-saved temporaries: a called function may overwrite them, so the caller saves them if it still needs them."),
    ("r16-r23", "", "Callee-saved: a function that uses them must restore their old values before it returns."),
    ("et", "r24", "Exception temporary, reserved for the exception handler, so it has one free register without saving anything first."),
    ("bt", "r25", "Breakpoint temporary: the same idea, reserved for the debugger."),
    ("gp", "r26", "Global pointer: points into the small-data area, so global variables near it are reached in one instruction."),
    ("sp", "r27", "Stack pointer: the top of the stack, which grows downwards."),
    ("fp", "r28", "Frame pointer: a fixed point in the current function's stack frame. Optional."),
    ("ea", "r29", "Exception return address: where an interrupt or exception happened; `eret` jumps back there."),
    ("sstatus", "r30", "Normally called ba, the breakpoint return address used by `bret`. With shadow register sets it holds the saved status instead, and CPUlator labels it that way."),
    ("ra", "r31", "Return address: `call` puts the return address here, and `ret` jumps to it."),
];

/// (register, control number, role).
const CONTROL: [(&str, &str, &str); 5] = [
    ("status", "ctl0", "The processor's state. Bit 0, PIE, turns all interrupts on or off; bit 1, U, selects user mode (1) or supervisor mode (0); further bits deal with the MMU and shadow register sets."),
    ("estatus", "ctl1", "A copy of `status` taken the moment an exception or interrupt happens; `eret` copies it back."),
    ("bstatus", "ctl2", "The same for a break (the debugger); `bret` copies it back."),
    ("ienable", "ctl3", "One bit per interrupt line (IRQ 0 to 31). An interrupt only gets through when its bit is 1."),
    ("ipending", "ctl4", "Which interrupts are waiting right now: the IRQ lines that are active and enabled. Read-only; a handler reads it to find out which device to serve."),
];

const GENERAL_NOTE: &str = "r0 to r31, 32 bits each. CPUlator lists r0 to r23 by number and r24 to r31 by their special names.";

const CONTROL_NOTE: &str =
    "Read with `rdctl` and written with `wrctl`; ordinary instructions cannot use them.";

const FLOW: &str = "A device raises an interrupt - but only if its bit is set in `ienable` and PIE in `status` is 1. The processor then copies `status` into `estatus`, saves the return address in `ea`, turns PIE off, and jumps to the exception handler.\n\nThe handler reads `ipending` to see which device it was. At the end, `eret` restores `status` from `estatus` and jumps back to `ea`.\n\nCompared with this app's courses: Nios II is load-store with a zero register, like AArch64 and RISC-V, but its 32 registers are only 32 bits wide, and its calling convention is its own.";

const SYS_SUMMARY: &str =
    "CPUlator's two lists, Architecture and System: what a system is, and which to pick.";

const SYS_INFO: &str = "In CPUlator the architecture is the instruction set (Nios II, ARMv7, MIPS32, RISC-V RV32); the system is a whole simulated computer around a processor of that architecture: memory and devices at fixed addresses. The System list decides what runs.";

/// (heading, text) sections of /assem/simulators/cpulator/systems.
const SYS_SECTIONS: [(&str, &str); 5] = [
    (
        "Architecture and system",
        "CPUlator's start screen, Choose a system to simulate, has two lists. Architecture is the instruction set: Nios II, ARMv7, MIPS32r5, MIPS32r6 or RISC-V RV32 - which instructions and registers the processor has. System is a whole simulated computer built around a processor of that architecture: memory at fixed addresses, and devices such as LEDs, switches, push buttons, timers, a serial port and a screen.\n\nEach system belongs to exactly one architecture. The Architecture list only narrows the System list; what runs is the system that is selected (blue), and its name in the address above Go, `?sys=...`. A grey ARMv7 under Architecture with Nios II DE2 selected under System starts a Nios II - and the Registers panel then shows Nios II's registers.",
    ),
    (
        "Generic, board, (v16.1)",
        "generic: only the processor and memory, no devices - the closest to what this app's courses do, a program that computes and ends. ARMv7 generic is `?sys=arm`, Nios II generic `?sys=nios`.\n\nA board name - DE1-SoC, DE2-115, DE2, DE0 and others - adds the devices of that Terasic/Altera teaching board, the boards of Intel's FPGA University Program, at the addresses its teaching computer puts them. A program lights the board's LEDs or reads its switches with stores and loads to those addresses. ARMv7 DE1-SoC is `?sys=arm-de1soc`; there the red LEDs are at `0xFF200000` and the switches at `0xFF200040`.\n\nA version in brackets, (v16.1), is the same board with the older memory layout of Intel's teaching software version 16.1, for course material written against it.",
    ),
    (
        "One board, two architectures",
        "The DE1-SoC board carries a Cyclone V SoC chip, which holds two kinds of processor. ARMv7 DE1-SoC uses the two Arm Cortex-A9 cores built into the chip (its hard processor system). Nios II DE1-SoC uses a Nios II, a soft processor that exists only once it is loaded into the chip's FPGA part.\n\nSame board, two processors - so two instruction sets and two register lists, but largely the same devices at the same addresses. That is why the board appears under both architectures.",
    ),
    (
        "Which system to pick",
        "For programs like this app's courses - compute, then end - pick the generic system of the architecture. For ARMv7 that is `?sys=arm`: the registers `r0`-`r12`, `sp`, `lr`, `pc` and `cpsr` are those of the Arm 32-bit family page. CPUlator offers neither AArch64 nor x86-64.\n\nTo drive hardware - LEDs, switches, the seven-segment display, a timer interrupt - pick a board system; a course that names a board (most use the DE1-SoC or DE10-Lite) tells which. To follow old course material, pick the (v16.1) variant if the addresses in it do not match.",
    ),
    (
        "Everywhere the same",
        "CPUlator runs in the browser, so the lists, the systems and the addresses are the same on every Linux distribution, on Windows and on macOS. A program written for a board system runs only there, or on the real board; to run it under Linux, its device accesses have to go - see Where you don't see it on the Platforms page.",
    ),
];

/// The sub-page tiles of a simulator's page; none for most simulators.
#[component]
pub fn SimTiles(slug: &'static str) -> Element {
    if slug != "cpulator" {
        return rsx! {};
    }
    rsx! {
        TileGrid {
            Tile {
                title: "Registers",
                info: INFO,
                to: Route::CpulatorRegistersPage {},
                p { class: NOTE_CLASS, "{SUMMARY}" }
            }
            Tile {
                title: "Systems",
                info: SYS_INFO,
                to: Route::CpulatorSystemsPage {},
                p { class: NOTE_CLASS, "{SYS_SUMMARY}" }
            }
        }
    }
}

/// A register table: name, other name, role.
#[component]
fn RegTable(
    head: [&'static str; 3],
    rows: Vec<(&'static str, &'static str, &'static str)>,
) -> Element {
    rsx! {
        div { class: "overflow-x-auto",
            table { class: "table table-sm",
                thead {
                    tr {
                        for h in head {
                            th { key: "{h}", class: "text-xs", "{h}" }
                        }
                    }
                }
                tbody {
                    for (name , alt , role) in rows {
                        tr { key: "{name}",
                            td { class: "whitespace-nowrap font-mono text-xs", "{name}" }
                            td { class: "whitespace-nowrap font-mono text-xs", "{alt}" }
                            td { RichText { text: role } }
                        }
                    }
                }
            }
        }
    }
}

/// /assem/simulators/cpulator/systems: CPUlator's Architecture and System
/// lists; the general idea is on /assem/platforms.
#[component]
pub fn CpulatorSystemsPage() -> Element {
    let link = "link link-primary link-hover";
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: link, to: Route::Assem {}, "Assem" }
                " / "
                Link { class: link, to: Route::SimulatorsPage {}, "Simulators" }
                " / "
                Link {
                    class: link,
                    to: Route::SimulatorPage {
                        name: "cpulator".into(),
                    },
                    "CPUlator"
                }
                " / Systems"
            }
            h1 { class: "text-2xl font-semibold", "Systems" }
            p { class: NOTE_CLASS,
                "{SYS_SUMMARY} The split is not CPUlator's own: every computer is an ISA plus a platform, explained on the "
                Link { class: link, to: Route::PlatformsPage {}, "Platforms page" }
                "."
            }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for (h , text) in SYS_SECTIONS {
                    section { key: "{h}", class: "mb-4 break-inside-avoid",
                        h2 { class: "mb-1 text-lg font-semibold", "{h}" }
                        RichText { text }
                    }
                }
            }
        }
    }
}

/// /assem/simulators/cpulator/registers: the Nios II registers CPUlator shows.
#[component]
pub fn CpulatorRegistersPage() -> Element {
    let link = "link link-primary link-hover";
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: link, to: Route::Assem {}, "Assem" }
                " / "
                Link { class: link, to: Route::SimulatorsPage {}, "Simulators" }
                " / "
                Link {
                    class: link,
                    to: Route::SimulatorPage {
                        name: "cpulator".into(),
                    },
                    "CPUlator"
                }
                " / Registers"
            }
            h1 { class: "text-2xl font-semibold", "Registers (Nios II)" }
            p { class: NOTE_CLASS,
                "Every register CPUlator's Nios II system shows: "
                span { class: "text-orange-500", "pc" }
                ", r0 to r31 and the control registers."
            }
            div { class: "gap-8 md:columns-2", RichText { text: INTRO } }
            div { class: "grid grid-cols-1 gap-6 xl:grid-cols-2",
                section { class: "flex flex-col gap-2",
                    h2 { class: "text-lg font-semibold", "General-purpose registers" }
                    RichText { text: GENERAL_NOTE, class: "text-base-content/70" }
                    RegTable {
                        head: ["Register", "Name", "Role"],
                        rows: GENERAL.to_vec(),
                    }
                }
                section { class: "flex flex-col gap-2",
                    h2 { class: "text-lg font-semibold", "Control registers" }
                    RichText { text: CONTROL_NOTE, class: "text-base-content/70" }
                    RegTable { head: ["Register", "Number", "Role"], rows: CONTROL.to_vec() }
                    h2 { class: "mt-4 text-lg font-semibold", "How they work together on an interrupt" }
                    div { class: "gap-8 md:columns-2 xl:columns-1", RichText { text: FLOW } }
                }
            }
        }
    }
}

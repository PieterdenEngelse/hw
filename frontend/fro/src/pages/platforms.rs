//! Platforms: what surrounds a processor - memory map, devices, boot - as
//! opposed to its ISA. Not called "systems": in this app that word means
//! Linux and Windows (pages/system.rs). The Assem page's Platforms tile
//! opens /assem/platforms, a tile per topic; each opens
//! /assem/platforms/:topic.
use crate::app::Route;
use crate::components::{plain, RichText, Tile, TileGrid, NOTE_CLASS};
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

pub struct Topic {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    info: &'static str,
    /// The topic's page, RichText: paragraphs split on a blank line.
    body: &'static str,
}

pub const INFO: &str = "A computer is an ISA plus a platform. The ISA says which instructions and registers the processor understands; the platform is everything around the processor: where memory and devices sit in the address space, which devices there are, how the machine starts, how interrupts reach the processor.\n\nThe same ISA appears on very different platforms: a Raspberry Pi, an Android phone and a home router can all be 32-bit Arm. Other names for a platform: machine (QEMU), board (embedded), system (CPUlator).";

pub const SUMMARY: &str =
    "What surrounds the processor: memory map, devices and boot, and why programs on Linux or Windows never see it.";

pub static TOPICS: [Topic; 5] = [
    Topic {
        slug: "isa-and-platform",
        title: "ISA and platform",
        summary: "The split itself: one ISA in a Raspberry Pi, a phone and a router, each a different platform.",
        info: "The ISA is the processor's language; the platform is the machine built around it. Two machines with the same ISA run the same instructions but have different memory, devices and boot.",
        body: "The ISA is a contract about the processor alone: its instructions, its registers, how instructions are encoded, what happens on an exception. It says nothing about what is connected to the processor - how much memory there is and at which addresses, whether there is a screen, where the serial port is, what runs first when the power comes on.\n\nThat is the platform: the processor plus memory, devices, the way they are wired into the address space, the interrupt controller, the firmware. A Raspberry Pi 2, a 2012 Android phone and a home router can all be ARMv7, so the same `add r0, r0, r1` works on all three. But the Pi has its devices from address `0x3F000000`, the phone's chip puts them elsewhere, and the router has no screen at all. A program that blinks an LED on one does nothing - or crashes - on another.\n\nx86 PCs are the exception that makes this easy to miss: since the IBM PC of 1981, PCs have shared one platform, extended rather than replaced - the BIOS and later UEFI, the same legacy devices at the same addresses, PCI to find the rest. Arm and RISC-V machines never had one common platform; standards such as Arm SystemReady (UEFI plus ACPI or device trees) are bringing servers and some boards closer to it.\n\nIn short: the ISA decides whether a program's instructions run; the platform decides whether its hardware accesses mean anything.",
    },
    Topic {
        slug: "memory-map",
        title: "Memory map and devices",
        summary: "Devices sit at fixed addresses: a store lights an LED, a load reads a switch.",
        info: "On Arm and RISC-V every device is reached through memory addresses (memory-mapped I/O); x86 also has a separate I/O-port space with in and out. Where each device sits is the platform's memory map.",
        body: "A platform's memory map says which addresses lead where: some to RAM, some to flash or ROM, and some to devices. A device appears as a few registers at fixed addresses - its own registers, not the processor's - and a program uses it with ordinary loads and stores. This is memory-mapped I/O.\n\nOn CPUlator's ARMv7 DE1-SoC system, the red LEDs are at `0xFF200000` and the switches at `0xFF200040`: `ldr r0, =0xFF200000`, `mov r1, #0b1010`, `str r1, [r0]` lights every second LED, and `ldr r2, [r0, #0x40]` reads the switches. On QEMU's Arm `virt` machine the serial port (a PL011) is at `0x09000000`, on its RISC-V `virt` machine (a 16550) at `0x10000000`. On a Raspberry Pi 4, the devices start at `0xFE000000`.\n\nx86 has, besides memory-mapped devices, a second address space of I/O ports, used with `in` and `out`: the first serial port is at port `0x3F8`. The VGA text screen, memory-mapped, is at `0xB8000`.\n\nTwo things make device registers unlike memory: reading one can change it (reading a serial port's data register takes the byte out), and the processor must not cache or reorder accesses to them. Operating systems map them uncached, and Arm and RISC-V have barrier instructions (`dmb`, `fence`) to keep the order.\n\nHow software learns the map: on PCs, firmware tables (ACPI) and the PCI bus describe the devices; on Arm and RISC-V boards a device tree - a small file the boot loader hands to the kernel - lists every device with its address and interrupt; Arm servers and Windows on Arm use ACPI too.",
    },
    Topic {
        slug: "boot",
        title: "Boot",
        summary: "What runs first on a platform: firmware, a boot loader, the kernel - different on every kind of machine.",
        info: "The ISA fixes where a processor starts after reset; the platform decides what code is there: BIOS or UEFI on PCs, a boot ROM and U-Boot on boards, a vector table in flash on microcontrollers.",
        body: "After reset a processor starts at an address its ISA, or its chip, fixes. What sits at that address is the platform's business, and it differs most between platforms.\n\nx86 PCs start at `0xFFFFFFF0`, near the top of the first 4 GiB, in 16-bit real mode, where the firmware's flash chip appears. The old BIOS then loaded the first sector of a disk to address `0x7C00` and jumped to it, still in real mode; UEFI firmware switches to 64-bit mode itself and starts a boot loader stored as a `.efi` file (a PE program, like a Windows `.exe`) in a FAT partition. Then GRUB, systemd-boot or the Windows Boot Manager loads the kernel.\n\nArm and RISC-V boards usually start in a boot ROM inside the chip, which loads a first small loader from flash or an SD card, which loads U-Boot or UEFI firmware, which loads the kernel and its device tree. The Raspberry Pi is unusual: its graphics core boots first, reads the firmware (from the SD card, or an EEPROM on the Pi 4 and 5), and only then starts the Arm cores at the kernel.\n\nMicrocontrollers are simplest: a Cortex-M reads the initial stack pointer from the first word of its vector table and the reset handler's address from the second, and runs from flash; there is no loader at all. On a Nios II, the address it starts at is chosen when the FPGA design is made.\n\nSimulators skip most of this: CPUlator puts the program in memory and starts at `_start`; QEMU's user mode starts a Linux program the way the kernel would.",
    },
    Topic {
        slug: "who-chooses",
        title: "Who chooses it",
        summary: "CPUlator's systems, QEMU's -M, Linux device trees, Arduino and STM32 boards, linker scripts.",
        info: "Wherever code meets hardware directly, a platform is chosen next to the ISA: a system in CPUlator, a machine in QEMU, a device tree for Linux, a board in embedded tools, a memory layout in the linker script.",
        body: "Wherever a program meets hardware directly, a platform has to be chosen besides the ISA - each tool with its own word for it.\n\nSimulators and emulators: CPUlator has an Architecture list and a System list (`?sys=arm` for a bare ARMv7, `?sys=arm-de1soc` for the DE1-SoC board). QEMU in system mode has `-M` for the machine and `-cpu` for the processor: `qemu-system-arm -M raspi2b`, `-M vexpress-a9` or `-M virt`; `-M help` lists them. Bochs describes the PC in its `bochsrc`, gem5 in a Python script.\n\nOperating systems: the Linux kernel has one directory per ISA (`arch/arm`, `arch/arm64`, `arch/riscv`) and describes each board separately in a device tree source (`.dts`) under `arch/*/boot/dts/`; one arm64 kernel then runs on hundreds of boards, given the right `.dtb`. Distributions ship those files with the kernel (on Debian and Ubuntu in `/usr/lib/linux-image-*/`, on Fedora in `/boot/dtb`). Windows takes the opposite route: Windows on Arm runs only on platforms that describe themselves with UEFI and ACPI, as PCs do.\n\nEmbedded development: the Arduino IDE has Tools > Board, STM32CubeIDE starts by choosing the chip, PlatformIO a `board =` line, embedded Rust a target such as `thumbv7em-none-eabihf` plus a crate for the chip. Under all of them, a linker script states the memory map - where flash and RAM are - so the program lands at the right addresses.\n\nThe GNU target names do not name a platform: `arm-none-eabi` means no operating system, `arm-linux-gnueabihf` means Linux; the board is chosen elsewhere.",
    },
    Topic {
        slug: "hidden",
        title: "Where you don't see it",
        summary: "Programs on Linux and Windows, qemu-user, MARS and RARS: why the courses here need only the ISA.",
        info: "An operating system hides the platform: programs ask it through system calls (Linux) or kernel32 (Windows) and cannot reach device addresses at all. Teaching simulators imitate such an OS.",
        body: "A program on Linux or Windows never touches the platform. To write text it does not store bytes into a serial port's register; it asks the kernel - with `syscall`, `svc #0` or `ecall` on Linux, through `WriteFile` in `kernel32.dll` on Windows - and the kernel's drivers deal with the hardware. The program could not do otherwise: its addresses are virtual, and the device addresses are not mapped into its address space, so `str r1, [r0]` to `0xFF200000` ends in a segmentation fault.\n\nThat is why the courses in this app need only the ISA and the operating system. Their programs run unchanged on any x86-64 PC, or on any AArch64 Linux machine - a Raspberry Pi, a phone, a server, a Mac in a virtual machine - whatever the board. And `qemu-aarch64` in user mode simulates no board at all: just the processor, with Linux system calls passed to the real kernel underneath.\n\nThe teaching simulators MARS, RARS, SPIM and Venus do the same in small: they imitate a minimal operating system with services behind `syscall` or `ecall` (print a number, read a line, exit), so they need no platform either. MARS's and RARS's memory-mapped tools - the bitmap display, the keyboard - are the exception: there the program writes to fixed addresses, as on a board.\n\nThe platform comes back as soon as code runs without an operating system, or is part of one: boot code, firmware, drivers, microcontroller programs, a CPUlator system with LEDs. This holds on every Linux distribution and on Windows alike.",
    },
];

/// On the Assem page: title, info and summary; the topics are on the page
/// its title opens.
#[component]
pub fn PlatformsTile() -> Element {
    rsx! {
        Tile { title: "Platforms", info: INFO, to: Route::PlatformsPage {},
            p { class: NOTE_CLASS, "{SUMMARY}" }
        }
    }
}

/// /assem/platforms: a tile per topic.
#[component]
pub fn PlatformsPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / Platforms"
            }
            h1 { class: "text-2xl font-semibold", "Platforms" }
            div { class: "gap-8 md:columns-2", RichText { text: INFO } }
            TileGrid {
                for t in TOPICS.iter() {
                    Tile {
                        key: "{t.slug}",
                        title: t.title,
                        info: plain(t.info),
                        to: Route::PlatformTopicPage { topic: t.slug.to_string() },
                        p { class: NOTE_CLASS, "{t.summary}" }
                    }
                }
            }
        }
    }
}

/// /assem/platforms/:topic: one topic, its text in newspaper columns.
#[component]
pub fn PlatformTopicPage(topic: String) -> Element {
    let Some(t) = TOPICS.iter().find(|t| t.slug == topic) else {
        return rsx! { PageNotFound { segments: vec!["assem".into(), "platforms".into(), topic] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / "
                Link { class: "link link-primary link-hover", to: Route::PlatformsPage {}, "Platforms" }
                " / {t.title}"
            }
            h1 { class: "text-2xl font-semibold", "{t.title}" }
            p { class: NOTE_CLASS, "{t.summary}" }
            div { class: "gap-8 md:columns-2 xl:columns-3", RichText { class: "mb-3", text: t.body } }
        }
    }
}

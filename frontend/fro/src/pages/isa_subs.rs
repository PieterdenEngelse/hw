//! The subtypes of each ISA on /assem/isas (generations, versions, core
//! families): a tile each on the ISA's page, whose title opens
//! /assem/isas/:isa/:sub.

pub struct Sub {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
    /// The subtype's page, RichText: paragraphs split on a blank line.
    pub body: &'static str,
}

/// The subtypes of the ISA with this slug; empty for an unknown one.
pub fn of(isa: &str) -> &'static [Sub] {
    match isa {
        "x86" => &X86,
        "arm" => &ARM,
        "risc-v" => &RISCV,
        "mips" => &MIPS,
        "power" => &POWER,
        "sparc" => &SPARC,
        _ => &[],
    }
}

static X86: [Sub; 4] = [
    Sub {
        slug: "16-bit",
        title: "16-bit x86 (8086)",
        summary: "The 8086 (1978) and 80286: 16-bit registers, segments, real mode; what every x86 still starts in.",
        info: "8086/8088 (1978-79), 80286 (1982). 16-bit registers, memory reached through segments: 1 MiB in real mode, 16 MiB in the 286's protected mode.",
        body: "The 8086 (1978) and its cheaper twin the 8088, in the IBM PC of 1981, started x86. Registers are 16 bits (`ax`, `bx`, `cx`, `dx`, `si`, `di`, `bp`, `sp`), and memory is reached through segments: an address is a segment register times 16 plus an offset, which reaches 1 MiB. That way of working is called real mode. The 80286 (1982) added protected mode, with up to 16 MiB and memory protection between programs.\n\nMS-DOS and the PC BIOS ran in real mode, and every x86 processor still starts in it when switched on: the firmware or boot loader switches to 32 or 64-bit mode within the first instructions. UEFI firmware does this before any operating system code runs.\n\nToday 16-bit code appears in boot sectors and old DOS programs. GNU as builds it with `.code16`, NASM with `bits 16`; DOSBox or `qemu-system-i386` runs it on Linux and Windows. 64-bit Windows no longer runs 16-bit programs at all.",
    },
    Sub {
        slug: "ia-32",
        title: "IA-32 (i386)",
        summary: "The 80386 (1985) made x86 32-bit: eax and the others, paging, a flat 4 GiB address space.",
        info: "32-bit x86, from the 80386 (1985). Registers eax to esp, paging, flat 4 GiB memory. Also called i386, i686, x86-32. Being retired by Windows and Linux.",
        body: "The 80386 (1985) widened the registers to 32 bits (`eax`, `ebx`, ... `esp`) and added paging: each program gets a flat address space of 4 GiB, mapped by the operating system onto physical memory. Intel called the result IA-32; Linux calls it i386, or i686 for the Pentium Pro (1995) level that distributions built for.\n\nLater processors added to it without changing the base: the 486 put the x87 floating-point unit on the chip, the Pentium MMX added MMX, the Pentium III SSE, the Pentium 4 SSE2. PAE lets a 32-bit system use more than 4 GiB of physical memory, though each program still sees 4 GiB.\n\nIt is on its way out. Windows 11 has no 32-bit version (Windows 10 was the last); 64-bit Windows still runs 32-bit programs. Fedora, Ubuntu and openSUSE no longer install on 32-bit PCs, and Debian 13 keeps i386 mainly for running 32-bit programs on a 64-bit system. Arch never had it; NixOS builds i686 packages only for that same use.\n\nOn x86-64 Linux, `as --32` and `ld -m elf_i386` build 32-bit programs, and the processor runs them directly.",
    },
    Sub {
        slug: "x86-64",
        title: "x86-64 (AMD64)",
        summary: "AMD's 64-bit x86 (2003), adopted by Intel: 16 registers, RIP-relative addresses, SSE2 as standard.",
        info: "64-bit x86 from AMD (Opteron, Athlon 64, 2003); Intel followed in 2004. Also amd64, x64, Intel 64. 16 general registers rax to r15.",
        body: "AMD extended x86 to 64 bits in 2003 with the Opteron and Athlon 64, while Intel was betting on a different ISA, Itanium (IA-64). Intel adopted AMD's design in 2004 as EM64T, now Intel 64. Names for the same thing: x86-64, amd64 (Debian, Ubuntu, BSDs), x86_64 (Fedora, RHEL, Arch, the kernel), x64 (Windows).\n\nIn 64-bit long mode the registers are 64 bits (`rax` ...), and there are 16 instead of 8: `r8` to `r15` are new. Addresses can be relative to the instruction pointer (`[rip + label]`), which makes position-independent code cheap. SSE2 is always there, so floating point no longer needs x87. Virtual addresses are 48 bits (256 TiB), 57 with five-level paging. Segments are mostly gone: only `fs` and `gs` remain, for thread-local data.\n\nIt is the standard x86 today: every desktop Linux distribution, Windows 10 and 11, the BSDs. A 64-bit system runs 32-bit programs too, in compatibility mode. This app's x86-64 course is written for it.",
    },
    Sub {
        slug: "levels",
        title: "Microarchitecture levels (v2, v3, v4)",
        summary: "x86-64-v1 to v4: groups of extensions a distribution may require, from SSE4.2 to AVX-512.",
        info: "Defined in 2020 by AMD, Intel, Red Hat and SUSE. v1 is the 2003 baseline, v2 adds SSE4.2 and POPCNT, v3 AVX2, v4 AVX-512.",
        body: "x86-64 has gained many extensions since 2003, and a program built to use them crashes on a processor without them. In 2020 AMD, Intel, Red Hat and SUSE grouped them into levels, so that a distribution can say which processors it needs:\n\nx86-64-v1: the 2003 baseline, SSE2. x86-64-v2: adds SSE3, SSSE3, SSE4.1, SSE4.2, POPCNT and CMPXCHG16B - processors from about 2009 (Intel Nehalem, AMD Bulldozer). x86-64-v3: adds AVX, AVX2, BMI1, BMI2, FMA and MOVBE - from about 2013 (Intel Haswell, AMD Excavator). x86-64-v4: adds AVX-512 - some Intel server and desktop chips, AMD from Zen 4.\n\nRHEL 9 requires v2, RHEL 10 v3; openSUSE and Ubuntu offer v3 builds; Windows 11 24H2 needs SSE4.2 and POPCNT, which amounts to v2. Debian, Fedora and Arch still build for v1.\n\nTo see which levels this processor has: on Linux with glibc 2.33 or later, `/lib64/ld-linux-x86-64.so.2 --help` lists them as supported or not (on NixOS, run the `ld-linux-x86-64.so.2` of the glibc package). GCC and Clang build for a level with `-march=x86-64-v3`.",
    },
];

static ARM: [Sub; 8] = [
    Sub {
        slug: "arm7",
        title: "ARM7",
        summary: "The ARM7TDMI (1994, ARMv4T): the core that made ARM common, in the Game Boy Advance and early iPods.",
        info: "A core family, not an architecture version: the ARM7TDMI implements ARMv4T. 32-bit, 3-stage pipeline, no cache or MMU, Thumb added.",
        body: "ARM names its cores and its architecture versions separately, and the two are easy to mix up: ARM7 is a core family, and its best-known member, the ARM7TDMI (1994), implements the architecture version ARMv4T. Likewise ARM9 is not ARMv9.\n\nThe letters say what it has: T Thumb, the 16-bit instruction encoding that makes code about a third smaller; D debug support; M a fast multiplier; I the EmbeddedICE debug logic. It has a three-stage pipeline, one bus for code and data, and usually no cache and no MMU, so it cannot run Linux as such (uClinux ran on it).\n\nIt was in the Game Boy Advance, as the second processor of the Nintendo DS, in early iPods, in many mobile phones of the late 1990s and 2000s, and in countless microcontrollers (NXP LPC2000, Atmel AT91SAM7). Cortex-M cores have replaced it in new designs.\n\nGNU as builds for it with `-march=armv4t`; the bare-metal cross binutils are package `binutils-arm-none-eabi` on Debian and Ubuntu, `arm-none-eabi-binutils` on Fedora and Arch, and the Arm GNU Toolchain download on Windows.",
    },
    Sub {
        slug: "arm9",
        title: "ARM9",
        summary: "ARM9 cores (ARMv4T and ARMv5TE, 1998 on): caches and an MMU, so they run Linux; phones of the 2000s.",
        info: "Core family: ARM9TDMI (ARMv4T), ARM926EJ-S and ARM946E-S (ARMv5TE). 5-stage pipeline, separate caches, MMU. The floor of Debian armel.",
        body: "The ARM9 family (from 1998) has a five-stage pipeline and separate instruction and data caches, so it runs faster than ARM7 at the same clock. The ARM9TDMI implements ARMv4T; the ARM926EJ-S and ARM946E-S implement ARMv5TE, which adds DSP-style multiply instructions, and the J in 926EJ-S is Jazelle, hardware that ran Java bytecode directly.\n\nMost ARM9 chips have an MMU, so they run full Linux. The ARM926EJ-S was in many phones, routers, network storage boxes and e-book readers of the 2000s; the ARM946E-S (with a memory protection unit instead of an MMU) was the main processor of the Nintendo DS.\n\nDebian's armel port is built for ARMv5TE, so it runs on an ARM926EJ-S; Debian is the last large distribution with such a port. Windows never ran on it.\n\nGNU as builds for it with `-march=armv5te`. The Linux cross binutils are `binutils-arm-linux-gnueabi` on Debian and Ubuntu, and `qemu-arm` (qemu-user) runs the programs on an x86-64 PC.",
    },
    Sub {
        slug: "arm11",
        title: "ARM11",
        summary: "ARM11 cores (ARMv6, 2002): the first iPhone and the first Raspberry Pi.",
        info: "Core family implementing ARMv6: ARM1136, ARM1176JZF-S, ARM11 MPCore. 8-stage pipeline, SIMD media instructions, unaligned access.",
        body: "ARM11 (2002) implements ARMv6. The version added SIMD instructions that work on four bytes or two halfwords in one 32-bit register (for audio and video), unaligned memory access, better multiprocessor support, and TrustZone, the secure world, in the ARM1176. The pipeline grew to eight stages.\n\nThe ARM1176JZF-S was in the first iPhone (2007) and in the first Raspberry Pi (2012) and the Raspberry Pi Zero; F means it has a floating-point unit (VFPv2). The ARM11 MPCore was an early multicore design.\n\nBecause of the first Raspberry Pi, Raspberry Pi OS's 32-bit version is built for ARMv6 with hardware floating point; Debian's armhf port needs ARMv7 and does not run on it. Windows never ran on ARMv6.\n\nGNU as builds for it with `-march=armv6`; cross binutils as for ARM9 (`binutils-arm-linux-gnueabihf` for the hard-float variant on Debian and Ubuntu), and `qemu-arm` runs the programs.",
    },
    Sub {
        slug: "cortex-m",
        title: "Cortex-M",
        summary: "Arm's microcontroller cores (ARMv6-M to ARMv8.1-M): Thumb only, no MMU; in STM32 and the Raspberry Pi Pico.",
        info: "M profile: Cortex-M0/M0+ (ARMv6-M), M3/M4/M7 (ARMv7-M), M23/M33/M55/M85 (ARMv8-M). Thumb instructions only, interrupt controller built in.",
        body: "Since ARMv7, Arm splits its architecture into three profiles: A for application processors that run a full operating system, R for real-time, and M for microcontrollers. Cortex-M is the M profile, and the most-sold ARM cores of all.\n\nThe cores: Cortex-M0 and M0+ (ARMv6-M, the smallest), M3, M4 (with DSP instructions and optional floating point) and M7 (ARMv7-M), and M23, M33, M55 and M85 (ARMv8-M, with TrustZone; M55 and M85 add the Helium vector extension). They run only Thumb instructions (no 4-byte A32), have no MMU - at most a memory protection unit - and a built-in interrupt controller (NVIC) that can call a plain function as an interrupt handler.\n\nThey are in STM32, NXP, Nordic and Microchip SAM microcontrollers, in the Raspberry Pi Pico (RP2040: two M0+; RP2350: two M33, or two RISC-V Hazard3 cores, chosen at boot), and as helper cores in larger chips. They run firmware or a small real-time OS such as FreeRTOS or Zephyr, not Linux or Windows.\n\nThe bare-metal tools: `binutils-arm-none-eabi` on Debian and Ubuntu, `arm-none-eabi-binutils` on Fedora and Arch, the Arm GNU Toolchain on Windows; `as -mcpu=cortex-m4 -mthumb`.",
    },
    Sub {
        slug: "cortex-r",
        title: "Cortex-R",
        summary: "Arm's real-time cores (ARMv7-R, ARMv8-R): predictable timing for disk controllers, modems and cars.",
        info: "R profile: Cortex-R4, R5, R7, R8 (ARMv7-R), R52 (ARMv8-R), R82 (64-bit ARMv8-R). Memory protection unit, fast interrupts, lockstep pairs.",
        body: "Cortex-R is the R profile: cores for jobs that must answer within a fixed time, every time. They run A32 and Thumb like a 32-bit application core, but with a memory protection unit instead of an MMU, tightly coupled memory with fixed access time beside the caches, and fast, predictable interrupt handling. Many can run two cores in lockstep, executing the same instructions and comparing results, to catch hardware faults - which safety standards for cars require.\n\nThe cores: Cortex-R4, R5, R7 and R8 (ARMv7-R), R52 (ARMv8-R, with a hypervisor level for separating tasks), and R82, the first 64-bit R core (ARMv8-R AArch64, 2020), aimed at storage controllers and able to run Linux.\n\nThey are in hard disk and SSD controllers, 4G and 5G modems, car brake and airbag controllers, and as safety or management cores in larger chips (the Xilinx Zynq UltraScale+ has two R5s next to its A53s). They run a real-time OS such as FreeRTOS, Zephyr, AUTOSAR or SafeRTOS, not Windows.\n\nTools as for Cortex-M (`arm-none-eabi` binutils), with `-mcpu=cortex-r5`.",
    },
    Sub {
        slug: "armv7-a",
        title: "ARMv7-A (32-bit Cortex-A)",
        summary: "The 32-bit application profile (2005): Cortex-A8, A9, A7, A15; smartphones until 2014, Debian armhf.",
        info: "A profile, 32-bit: Cortex-A5, A7, A8, A9, A15, A17. A32 plus Thumb-2, NEON SIMD, VFPv3. Debian's armhf port is built for it.",
        body: "ARMv7-A (2005) is the 32-bit application profile, the first under the Cortex name: Cortex-A8 (2005), A9 (multicore), A5, A7, A15 and A17. It brought Thumb-2, which mixes 2 and 4-byte instructions so Thumb code loses almost no speed, NEON, a 128-bit SIMD unit, and the VFPv3 floating-point unit; later cores added virtualization and large physical addresses (LPAE).\n\nIt ran nearly every smartphone and tablet from about 2009 to 2014 - Apple's A4 to A6, Samsung's Exynos, Qualcomm's Snapdragon (with Qualcomm's own compatible cores) - the Raspberry Pi 2, and Windows RT tablets (2012), the first Windows on Arm.\n\nDebian's armhf port needs ARMv7 with VFPv3; Fedora dropped 32-bit Arm in Fedora 37, Ubuntu still ships armhf. 64-bit ARMv8 cores mostly still run ARMv7 code in their AArch32 state, though Apple's and newer Cortex cores have dropped it.\n\nGNU as builds for it with `-march=armv7-a`; the cross binutils are `binutils-arm-linux-gnueabihf` on Debian and Ubuntu, and `qemu-arm` runs the programs.",
    },
    Sub {
        slug: "armv8-a",
        title: "ARMv8-A (AArch64)",
        summary: "The 64-bit Arm (2011): AArch64 with 31 registers and fixed 4-byte instructions; phones, Macs, servers.",
        info: "Adds the 64-bit AArch64 state (A64 instructions) next to 32-bit AArch32. Point versions v8.1 to v8.9 add atomics, pointer authentication and more.",
        body: "ARMv8-A (2011) added AArch64, a new 64-bit execution state with its own instruction set, A64: fixed 4-byte instructions, 31 general-purpose 64-bit registers (`x0` to `x30`, `w0` to `w30` for their lower 32 bits), a separate stack pointer and zero register, and no more conditional execution on every instruction. The 32-bit instructions live on as the AArch32 state. Apple's A7 in the iPhone 5s (2013) was the first AArch64 chip; Arm's own cores include Cortex-A53, A57, A72 (Raspberry Pi 4) and A76 (Raspberry Pi 5).\n\nPoint versions add features a program can test for: v8.1 atomic instructions (LSE), v8.2 half-precision floating point, v8.3 pointer authentication, v8.5 branch target identification and memory tagging. Linux reports them in `/proc/cpuinfo` under Features.\n\nIt runs Android, iOS, macOS on Apple silicon, Windows 11 on Arm, and the arm64 (aarch64) versions of Debian, Ubuntu, Fedora, RHEL, openSUSE, Arch Linux ARM and NixOS. This app's Arm course is written for AArch64.\n\nCross tools on x86-64: `binutils-aarch64-linux-gnu` on Debian, Ubuntu and Fedora, `aarch64-linux-gnu-binutils` on Arch, and `qemu-aarch64` to run the programs.",
    },
    Sub {
        slug: "armv9-a",
        title: "ARMv9-A",
        summary: "Arm's current version (2021): SVE2 vectors, confidential computing; Graviton4, Nvidia Grace, Apple M4.",
        info: "Builds on ARMv8.5-A: SVE2 scalable vectors, Realm Management Extension (Confidential Compute Architecture), more memory-safety features.",
        body: "ARMv9-A (2021) is AArch64 with more required features, not a new instruction set: a program for ARMv8-A runs unchanged. It starts from ARMv8.5-A and makes SVE2 part of it: scalable vectors, where the program does not fix the vector length - the same code runs on 128-bit vectors in a phone and 512-bit ones in a server. It also brings the Realm Management Extension, the base of Arm's Confidential Compute Architecture, in which a virtual machine is protected even from the hypervisor that runs it. Later point versions add SME, a matrix extension for machine learning.\n\nArm's ARMv9 cores include Cortex-X2 and later, A710, A510, and the Neoverse N2 and V2 server cores. They are in recent Android phones, Amazon's Graviton4, Nvidia's Grace, Microsoft's Cobalt 100, and Apple's M4, which implements ARMv9.2 with SME.\n\nFor an operating system nothing changes: the same arm64 versions of Linux distributions, Windows 11 on Arm and macOS run on it, and use the new features where they find them. GNU as builds for it with `-march=armv9-a`; tools as for ARMv8-A.",
    },
];

static RISCV: [Sub; 4] = [
    Sub {
        slug: "rv32i",
        title: "RV32I",
        summary: "The 32-bit integer base: about 40 instructions, 32 registers; the RISC-V of microcontrollers.",
        info: "32-bit base integer ISA, with extensions such as M, A, F, C added by letter (RV32IMAC, RV32IMC). In ESP32-C3, the RP2350's Hazard3 cores, GD32V.",
        body: "RV32I is the 32-bit base: 32 registers of 32 bits (`x0` hard-wired to zero), and about 40 instructions - integer arithmetic, logic, shifts, loads and stores, branches, jumps, and calls into the system. It has no multiply, no floating point and no atomics; those are extensions, written as letters after the base: RV32IMC adds multiply/divide and 2-byte compressed instructions, RV32IMAC atomics as well.\n\nIt is the RISC-V of microcontrollers: Espressif's ESP32-C3 and C6 (RV32IMC and RV32IMAC), GigaDevice's GD32VF103, the Hazard3 cores in the Raspberry Pi RP2350, and many helper cores inside larger chips. They run firmware, FreeRTOS or Zephyr; Linux can run on RV32 with an MMU, but no major distribution builds for it.\n\nBare-metal tools: package `binutils-riscv64-unknown-elf` on Debian and Ubuntu, `riscv64-elf-binutils` on Arch (the 64-bit tools build 32-bit code with `-march=rv32imac -mabi=ilp32`), or a vendor toolchain such as Espressif's ESP-IDF, which also installs on Windows. `qemu-riscv32` runs Linux user programs.",
    },
    Sub {
        slug: "rv32e",
        title: "RV32E",
        summary: "The embedded base: RV32I with 16 registers instead of 32, for the smallest cores.",
        info: "Like RV32I but only registers x0 to x15, which saves chip area. Used in tiny microcontrollers such as WCH's CH32V003 (RV32EC).",
        body: "RV32E is RV32I cut down to 16 registers (`x0` to `x15`) for the smallest cores: the register file is a large part of a tiny core's area, so halving it saves cost and power. The instructions are the same as RV32I, so code that uses only the lower 16 registers runs on both; an RV64E variant exists too.\n\nBecause fewer registers are available, the calling convention differs (the ilp32e ABI): fewer arguments go in registers, and code built for RV32I does not run on RV32E as it is.\n\nThe best-known chip is WCH's CH32V003 (RV32EC), a microcontroller that sells for a few cents; the base is also used for small management and control cores inside other chips. No operating system beyond firmware or a tiny real-time OS runs on it.\n\nGNU as builds for it with `-march=rv32ec -mabi=ilp32e`, using the same RISC-V bare-metal binutils as RV32I (`binutils-riscv64-unknown-elf` on Debian and Ubuntu, `riscv64-elf-binutils` on Arch); WCH's own MounRiver tools also run on Windows.",
    },
    Sub {
        slug: "rv64gc",
        title: "RV64I and RV64GC",
        summary: "The 64-bit base, and RV64GC - the combination every RISC-V Linux distribution builds for.",
        info: "RV64I is the 64-bit integer base. G = IMAFD plus Zicsr and Zifencei; with C, RV64GC is the baseline for Debian, Fedora, openSUSE and Arch riscv64.",
        body: "RV64I is the 64-bit base: the same 32 registers, now 64 bits wide, and the RV32I instructions plus versions that work on 32-bit values (`addw`, `ld`, `sd`). RV128I, a 128-bit base, is sketched in the specification but not finished.\n\nG stands for the general-purpose set: I, M (multiply/divide), A (atomics), F and D (single and double floating point), plus Zicsr and Zifencei (control registers and instruction-cache sync). RV64GC adds C, the 2-byte compressed instructions. That is what a Unix-like operating system needs, and RV64GC with an MMU (Sv39 paging) is the baseline of Debian's, Fedora's, openSUSE's and Arch's riscv64 ports.\n\nBoards: StarFive VisionFive 2 (SiFive U74 cores), Milk-V Mars, SiFive HiFive Unmatched, and many single-board computers since. Windows does not run on RISC-V.\n\nCross tools on x86-64: `binutils-riscv64-linux-gnu` on Debian and Ubuntu, `riscv64-linux-gnu-binutils` on Arch, `qemu-riscv64` to run programs; `qemu-system-riscv64` boots a whole distribution. On Windows, use WSL.",
    },
    Sub {
        slug: "profiles",
        title: "Profiles (RVA22, RVA23)",
        summary: "Named sets of required extensions, so software can count on more than RV64GC: RVA23 includes vectors.",
        info: "RVA profiles fix which extensions an application processor has. RVA22 (2022) and RVA23 (2024), which makes the V vector extension mandatory.",
        body: "With dozens of optional extensions, a program cannot know what a RISC-V processor offers - the same problem as x86-64's microarchitecture levels. Profiles solve it: a named set of extensions that a processor must have to claim the profile. RVA profiles are for application processors running a full OS (RVB for simpler ones, RVM for microcontrollers).\n\nRVA20 is essentially RV64GC. RVA22 (2022) adds bit-manipulation (Zba, Zbb, Zbs), cache-management and other extensions. RVA23 (ratified October 2024) makes the V vector extension and the hypervisor extension mandatory - the first profile meant for software that wants performance close to x86-64 and Arm.\n\nUbuntu 25.10 and later require RVA23, so they no longer run on older RV64GC boards, which stay with Ubuntu 24.04; Debian, Fedora and Arch still build for RV64GC. SpacemiT's K1 chip (2024) implements RVA22 with vectors; the first RVA23 boards arrived in 2025.\n\nGNU as builds for a profile with `-march=rva23u64` (binutils 2.43 and later); tools as for RV64GC.",
    },
];

static MIPS: [Sub; 4] = [
    Sub {
        slug: "mips-i",
        title: "MIPS I and II",
        summary: "The first MIPS (R2000, 1985; R3000): 32-bit, delay slots; SGI and DEC workstations, the PlayStation.",
        info: "MIPS I: R2000 (1985), R3000 (1988). MIPS II: R6000 (1990). 32-bit, load and branch delay slots. The PlayStation ran an R3000-based chip.",
        body: "MIPS I is the first version, in the R2000 (1985) and R3000 (1988). It is 32-bit, with 32 registers (`$zero` always 0), fixed 4-byte instructions, and two kinds of delay slot that show how the pipeline worked: the instruction after a branch always runs (branch delay slot), and a loaded value cannot be used by the very next instruction (load delay slot). The assembler fills these slots with `nop` unless told otherwise (`.set noreorder`).\n\nMIPS II (R6000, 1990) removed the load delay slot and added atomic load-linked / store-conditional (`ll`, `sc`), square root and more.\n\nThe R3000 ran SGI and DEC workstations; an R3000-based chip from LSI was the processor of the original PlayStation (1994). Textbooks and the simulators SPIM and MARS, used in many university courses on Linux and Windows, still teach MIPS I.\n\nGNU as builds it with `-march=mips1`; cross binutils are `binutils-mips-linux-gnu` and `binutils-mipsel-linux-gnu` on Debian and Ubuntu, and `qemu-mips` or `qemu-mipsel` runs Linux programs.",
    },
    Sub {
        slug: "mips-iii",
        title: "MIPS III to V",
        summary: "64-bit MIPS (R4000, 1991, and after): SGI's workstations, the Nintendo 64, the PlayStation 2.",
        info: "MIPS III: R4000 (1991), the first 64-bit microprocessor. MIPS IV: R8000, R10000. MIPS V: designed, never shipped. N64 and PS2 used MIPS III cores.",
        body: "MIPS III, in the R4000 (1991), made MIPS 64-bit - one of the first 64-bit microprocessors - with 64-bit registers and instructions such as `daddu` and `ld`, while still running 32-bit MIPS I and II programs. MIPS IV (R8000 1994, R10000 1996) added floating-point improvements and conditional moves; MIPS V was specified but no chip implemented it.\n\nSGI built its Indigo, Indy, Octane and Origin machines on these, running IRIX, its Unix, and its graphics workstations made MIPS famous in film effects. NEC's VR4300, a MIPS III core, was the Nintendo 64's processor, and the PlayStation 2's Emotion Engine had a MIPS III core (R5900) with 128-bit multimedia extensions. Windows NT ran on R4000-class MIPS machines until NT 4.0.\n\nToday these chips survive in retro computing; Linux and NetBSD still boot on some SGI machines.\n\nGNU as builds it with `-march=mips3` (or `mips4`), and the 64-bit Linux cross tools are `binutils-mips64-linux-gnuabi64` on Debian and Ubuntu, with `qemu-mips64` to run programs.",
    },
    Sub {
        slug: "mips32-64",
        title: "MIPS32 and MIPS64",
        summary: "The 1999 cleanup into two named architectures, with Releases 2 to 5: routers and set-top boxes.",
        info: "MIPS32 and MIPS64, Release 1 (1999) to Release 5 (2013). Delay slots kept. In Broadcom, Atheros and MediaTek router chips; Debian's mipsel used R2.",
        body: "In 1999 MIPS Technologies replaced the numbered versions with two architectures, MIPS32 and MIPS64, each a superset of the earlier versions of its width. Release 2 (2002) added bit-field instructions and better interrupt handling, and Releases 3 to 5 added microMIPS (a compact 2 and 4-byte encoding, like Thumb), virtualization and the MSA SIMD extension. The branch delay slot stays.\n\nThis was the MIPS of embedded systems: Broadcom, Atheros (Qualcomm) and MediaTek router chips - the MediaTek MT7621 with MIPS 1004Kc cores is in many home routers still - set-top boxes, printers and network gear. Loongson in China built its own MIPS64-compatible processors before moving to its LoongArch ISA.\n\nDebian's mipsel and mips64el ports were built for Release 2; Debian 13 dropped them. OpenWrt, the open-source router firmware, still supports many MIPS routers.\n\nGNU as builds it with `-march=mips32r2` or `mips64r2`; cross binutils `binutils-mipsel-linux-gnu` or `binutils-mips64el-linux-gnuabi64` on Debian and Ubuntu, and `qemu-mipsel` or `qemu-mips64el` runs programs.",
    },
    Sub {
        slug: "r6",
        title: "MIPS Release 6",
        summary: "The 2014 revision that removed delay slots and old instructions - not compatible with earlier MIPS.",
        info: "MIPS32/MIPS64 Release 6 (2014): compact branches without delay slots, many old instructions removed or re-encoded. Little adoption before MIPS moved to RISC-V.",
        body: "Release 6 (2014) was a deliberate break: to modernize MIPS, it dropped compatibility with earlier binaries. It added compact branches, which have no delay slot, removed old instructions such as the branch-likely family and `lwl`/`lwr` (unaligned loads), re-encoded others, and made unaligned memory access legal. A program built for Release 5 or earlier must be rebuilt for Release 6.\n\nImagination Technologies, which owned MIPS then, released R6 cores (the I6400 and P6600), and in 2018 the MIPS Open initiative briefly offered the ISA royalty-free. Few products used R6 before the company, renamed MIPS, announced in 2021 that its new designs would be RISC-V. nanoMIPS, a variable-length encoding derived from R6, appeared in a few chips.\n\nMost Linux distributions never built for it; its main use was in specific embedded products.\n\nGNU as builds it with `-march=mips32r6` or `mips64r6`, using the same cross binutils as MIPS32 and MIPS64, and qemu-user runs the programs with `-cpu` set to an R6 model (`qemu-mips64el -cpu I6400`).",
    },
];

static POWER: [Sub; 4] = [
    Sub {
        slug: "power1",
        title: "POWER (original)",
        summary: "IBM's first POWER (1990): RS/6000 workstations running AIX; the base of PowerPC.",
        info: "POWER1 (1990) and POWER2 (1993) in IBM's RS/6000 machines under AIX. Some instructions were dropped in PowerPC.",
        body: "The original POWER architecture (Performance Optimization With Enhanced RISC) came from IBM in 1990, in the RS/6000 workstations and servers, running AIX, IBM's Unix. It was 32-bit and superscalar from the start - it could run several instructions per clock - which few processors then did. POWER2 (1993) added quad-word floating-point loads and stores and was the processor of Deep Blue, the chess computer that beat Kasparov in 1997.\n\nWhen PowerPC was defined from it in 1991, a few POWER instructions were dropped (such as some string and multiply-quotient instructions) and others added, so POWER and PowerPC programs are mostly but not fully compatible. From POWER3 (1998) on, IBM's server chips implemented PowerPC, and the two lines converged.\n\nNo current system runs on the original POWER; AIX dropped it long ago. GNU as still knows it (`-mpwr`, `-mpwr2`), using the PowerPC cross binutils.",
    },
    Sub {
        slug: "powerpc",
        title: "PowerPC",
        summary: "Apple, IBM and Motorola's ISA (1991): Macs until 2006, GameCube, Wii, Xbox 360, PS3, car electronics.",
        info: "32-bit (601, 603, 604, G3, G4 with AltiVec) and 64-bit (620, 970 = G5). Consoles: GameCube, Wii, Wii U, Xbox 360, PS3 (Cell). Embedded: NXP/Freescale.",
        body: "PowerPC came from the AIM alliance - Apple, IBM and Motorola - in 1991, derived from POWER. It defined 32-bit and 64-bit versions from the start. The 32-bit chips were the 601, 603 and 604, the G3 (750) and the G4 (74xx, with the AltiVec SIMD unit); the 64-bit 970 was Apple's G5 (2003). Macs ran PowerPC from 1994 until Apple moved to Intel in 2006, with Mac OS 9 and then Mac OS X.\n\nGame consoles used it heavily: the GameCube, Wii and Wii U (G3 derivatives), the Xbox 360 (three IBM cores) and the PlayStation 3 (the Cell, a PowerPC core with eight vector co-processors). In embedded systems, Motorola's (later Freescale, now NXP) PowerQUICC, QorIQ and MPC5xxx chips are in network equipment, aircraft and car engine controllers. Windows NT 3.51 and 4.0 ran on PowerPC.\n\nMost Linux distributions have dropped 32-bit PowerPC; Debian keeps powerpc and ppc64 (big-endian) as unofficial ports, and Adélie and Void support it.\n\nCross binutils: `binutils-powerpc-linux-gnu` on Debian and Ubuntu, `qemu-ppc` or `qemu-ppc64` to run programs.",
    },
    Sub {
        slug: "power-isa-2",
        title: "Power ISA 2.x",
        summary: "The 2006 merge of POWER and PowerPC into one specification: POWER5 to POWER8, and Book E embedded.",
        info: "Power ISA 2.03 (2006) to 2.07 (2013). Book III-S for servers (POWER5-POWER8), Book III-E for embedded (e500). POWER8 brought little-endian ppc64le.",
        body: "In 2006 the PowerPC and POWER specifications were merged into one, the Power ISA, starting at version 2.03. It is organized in books: Book I is the instructions every implementation has, and Book III comes in two kinds - III-S for servers, with the classic hashed page table, and III-E (Book E) for embedded processors such as Freescale's e500 cores, with a software-managed TLB.\n\nIBM's server chips of this era: POWER5 (2004, simultaneous multithreading), POWER6 (2007, up to 5 GHz), POWER7 (2010, VSX vector-scalar instructions) and POWER8 (2014, Power ISA 2.07). POWER8 made little-endian mode practical for Linux, and the ppc64le port began: Ubuntu, RHEL 7.1, SUSE and Debian (as ppc64el) all target little-endian from POWER8 on.\n\nThese machines run AIX, IBM i (the successor of AS/400) and Linux, often several at once under IBM's PowerVM hypervisor. Debian's ppc64el needs POWER8; RHEL 9 and later need POWER9.\n\nCross binutils: `binutils-powerpc64le-linux-gnu` on Debian and Ubuntu; `qemu-ppc64le` runs programs, `qemu-system-ppc64` boots a ppc64le distribution.",
    },
    Sub {
        slug: "power-isa-3",
        title: "Power ISA 3.0 and 3.1",
        summary: "POWER9 (2017), Power10 (2021) and Power11 (2025): radix page tables, 8-byte prefixed instructions, matrix math.",
        info: "3.0: POWER9, radix MMU. 3.1: Power10 and Power11, 8-byte prefixed instructions, MMA matrix-multiply. Royalty-free through OpenPOWER since 2019.",
        body: "Power ISA 3.0 came with POWER9 (2017). It added a radix page table - a tree, like x86-64's and Arm's - next to the old hashed one, new vector instructions, and hardware support that helped in IBM's Summit and Sierra supercomputers. Version 3.0B was the one IBM opened in 2019: through the OpenPOWER Foundation, anyone may implement the Power ISA royalty-free, and IBM released Microwatt, a small open-source Power core.\n\nVersion 3.1, in Power10 (2021) and Power11 (2025), adds prefixed instructions: an 8-byte form that can carry 34-bit constants and addresses, breaking the rule of fixed 4-byte instructions for the first time. It also adds MMA, matrix-multiply instructions for machine learning on the processor itself.\n\nThese are IBM's current Power servers, running AIX, IBM i and Linux (RHEL, SUSE, Ubuntu, Debian ppc64el). Raptor Computing's Talos II and Blackbird workstations use POWER9 with fully open firmware.\n\nGNU as builds for them with `-mpower9` or `-mpower10`; tools as for Power ISA 2.x (`binutils-powerpc64le-linux-gnu`, `qemu-ppc64le -cpu power10`).",
    },
];

static SPARC: [Sub; 4] = [
    Sub {
        slug: "v7",
        title: "SPARC V7",
        summary: "The first SPARC (1987), in Sun-4 workstations: register windows, no multiply instruction.",
        info: "SPARC version 7 (1987): 32-bit, register windows, delay slots, a multiply-step instruction instead of multiply. First chips by Fujitsu for Sun-4 machines.",
        body: "SPARC version 7 (1987) was the first, in Sun's Sun-4 workstations, with the first chip made by Fujitsu (the MB86900). It is 32-bit, load-store, with fixed 4-byte instructions, a branch delay slot, and register windows: of the 32 registers a function sees, 8 are global, and 24 belong to a window that moves on each call - the caller's 'out' registers become the callee's 'in' registers, so arguments pass without copying.\n\nTo keep the chip simple, V7 had no integer multiply or divide: `mulscc`, a multiply step, did one bit at a time, and longer sequences or library routines built a whole multiplication.\n\nSun's SunOS ran on it, later Solaris; Linux's first SPARC port (sparc32) supported these machines, but current kernels have dropped them.\n\nGNU as builds it with `-Av7`; the cross binutils are `binutils-sparc64-linux-gnu` on Debian and Ubuntu, which also handle 32-bit code, and `qemu-sparc` runs 32-bit Linux programs.",
    },
    Sub {
        slug: "v8",
        title: "SPARC V8",
        summary: "SPARC version 8 (1990): multiply and divide added; SuperSPARC, and the LEON cores used in space.",
        info: "SPARC V8 (1990, IEEE 1754-1994): adds integer multiply and divide. SuperSPARC, microSPARC; LEON, the open radiation-tolerant core used by ESA.",
        body: "SPARC version 8 (1990) added the missing integer multiply and divide (`umul`, `smul`, `udiv`, `sdiv`) and quad-precision floating point, and was published as an IEEE standard, IEEE 1754-1994. Sun's SPARCstation workstations used it with the SuperSPARC and microSPARC chips; other companies built compatible machines, since the ISA was open through SPARC International.\n\nV8 lives on in space: LEON, a V8 core written by Jiri Gaisler for the European Space Agency and released as open source, comes in radiation-tolerant versions (LEON2 to LEON5, now from Frontgrade Gaisler) used in many ESA and other satellites and spacecraft. They run RTEMS, a real-time OS, or Linux.\n\nOn desktops V8 is history; Linux's sparc32 support for these workstations has been removed, though LEON keeps its own Linux support from the vendor.\n\nGNU as builds it with `-Av8`; tools as for V7, or Gaisler's own toolchains for LEON (BCC, also on Windows). `qemu-system-sparc -M leon3_generic` emulates a LEON3.",
    },
    Sub {
        slug: "v9",
        title: "SPARC V9 (UltraSPARC)",
        summary: "64-bit SPARC (1993): the UltraSPARC line of Sun's servers, and Fujitsu's SPARC64.",
        info: "SPARC V9 (1993): 64-bit registers and addresses, more floating-point registers, either byte order for data. UltraSPARC I to IV (Sun), SPARC64 (Fujitsu).",
        body: "SPARC version 9 (1993) made SPARC 64-bit: 64-bit registers and addresses, 32 double-precision floating-point registers, branches with prediction hints, atomic compare-and-swap, and loads and stores that can use either byte order for data (instructions stay big-endian). Register windows remain. 32-bit V8 programs still run.\n\nSun's UltraSPARC line implemented it, from UltraSPARC I (1995) to UltraSPARC IV, adding the VIS multimedia instructions, in workstations and in the large Sun Enterprise and Sun Fire servers of the dot-com era, running Solaris. Fujitsu built its own V9 chips, SPARC64, for its servers and the K computer, the world's fastest supercomputer in 2011.\n\nLinux has a sparc64 port (an unofficial Debian port, Gentoo), and OpenBSD and NetBSD run on these machines. Windows never did.\n\nGNU as builds it with `-Av9`; cross binutils `binutils-sparc64-linux-gnu` on Debian and Ubuntu, and `qemu-sparc64` runs 64-bit Linux programs.",
    },
    Sub {
        slug: "oracle-sparc",
        title: "UltraSPARC 2005 and Oracle SPARC",
        summary: "Many threads per chip, from Niagara (2005) to Oracle's SPARC M8 (2017), the last SPARC design.",
        info: "UltraSPARC Architecture 2005, then Oracle SPARC Architecture 2011: hyperprivileged mode, chip multithreading. T1 (Niagara), T2, T3-T5, M5-M8. Development stopped after M8.",
        body: "UltraSPARC Architecture 2005, later Oracle SPARC Architecture 2011, extends V9 with a hyperprivileged mode for a hypervisor (Logical Domains) and new instructions for cryptography. Its chips bet on many simple threads instead of a few fast ones: the UltraSPARC T1 (Niagara, 2005) had 8 cores of 4 threads each, ideal for web servers. Sun released the T1 and T2 designs as open source, OpenSPARC.\n\nOracle bought Sun in 2010 and continued with SPARC T3 to T5 and M5 to M8. The M8 (2017) has 32 cores of 8 threads, Data Analytics Accelerators for database queries, and Silicon Secured Memory, which tags memory to catch buffer overruns. Oracle then stopped SPARC development and laid off most of the team; it supports Solaris on SPARC for years more. Fujitsu's SPARC M12 servers, with its own SPARC64 XII, are the last line, and Fujitsu has announced their end.\n\nThey run Solaris 11; Oracle once had a Linux for SPARC, discontinued. GNU as builds for them with `-Av9v` or `-Av9m`; tools as for V9.",
    },
];

/// One difference between two subtypes of an ISA, on the ISA's Diff's page
/// (/assem/isas/:isa/diffs): `a` and `b` are subtype slugs, `body` RichText,
/// one point per paragraph.
pub struct Diff {
    pub a: &'static str,
    pub b: &'static str,
    pub body: &'static str,
}

/// The diffs between the subtypes of the ISA with this slug.
pub fn diffs(isa: &str) -> &'static [Diff] {
    match isa {
        "x86" => &X86_DIFFS,
        "arm" => &ARM_DIFFS,
        "risc-v" => &RISCV_DIFFS,
        "mips" => &MIPS_DIFFS,
        "power" => &POWER_DIFFS,
        "sparc" => &SPARC_DIFFS,
        _ => &[],
    }
}

static X86_DIFFS: [Diff; 3] = [
    Diff {
        a: "16-bit",
        b: "ia-32",
        body: "Registers: 16-bit `ax` ... become 32-bit `eax` ...; the 16-bit names stay as their lower halves.\n\nMemory: segment times 16 plus offset (1 MiB) gives way to a flat 4 GiB address space with paging, so every program gets its own memory.\n\nAddressing: any general register can be a base or index, scaled by 1, 2, 4 or 8 (`[ebx + esi*4]`); 16-bit code allows only `bx`, `bp`, `si`, `di`.\n\nCompatibility: IA-32 processors still run 16-bit code, in real mode or virtual-8086 mode.",
    },
    Diff {
        a: "ia-32",
        b: "x86-64",
        body: "Registers: 8 general registers of 32 bits become 16 of 64 bits (`rax` ... `r15`); 8 SSE registers become 16.\n\nAddressing: `[rip + label]` is new, so position-independent code needs no tricks; addresses are 64 bits, of which 48 (or 57) are used.\n\nFloating point: SSE2 replaces x87 as the normal way.\n\nCalls: arguments go in registers (`rdi`, `rsi`, ... on Linux; `rcx`, `rdx`, `r8`, `r9` on Windows) instead of on the stack.\n\nGone in 64-bit mode: most segmentation, `pusha`/`popa`, BCD instructions, virtual-8086 mode. 32-bit programs still run in compatibility mode.",
    },
    Diff {
        a: "x86-64",
        b: "levels",
        body: "Not a new mode: the levels are the same x86-64 with extensions that may be counted on.\n\nv1 is x86-64 as AMD defined it in 2003 (SSE2). v2 adds SSE3 to SSE4.2, POPCNT and CMPXCHG16B; v3 adds AVX, AVX2, BMI1/2, FMA and MOVBE; v4 adds AVX-512.\n\nA program built for a higher level stops with an illegal-instruction error on a processor below it; one built for v1 runs everywhere, but slower where it could have used the newer instructions.",
    },
];

static ARM_DIFFS: [Diff; 8] = [
    Diff {
        a: "arm7",
        b: "arm9",
        body: "Pipeline: 3 stages become 5, so the same clock runs code faster.\n\nMemory: separate instruction and data caches, and usually an MMU, so ARM9 runs full Linux; ARM7 has neither.\n\nInstructions: the ARMv5TE cores (ARM926EJ-S, ARM946E-S) add DSP multiplies, `clz` (count leading zeros) and `blx`, a call that switches between ARM and Thumb; ARM9TDMI is still ARMv4T like ARM7.",
    },
    Diff {
        a: "arm9",
        b: "arm11",
        body: "Version: ARMv5TE becomes ARMv6.\n\nInstructions: SIMD on bytes and halfwords inside a 32-bit register (`uadd8`, `sadd16`), `ldrex`/`strex` for atomic updates on multicore, unaligned loads and stores allowed.\n\nPipeline: 5 stages become 8. Security: TrustZone appears (ARM1176). Floating point: the VFPv2 unit is common (the F in ARM1176JZF-S).",
    },
    Diff {
        a: "arm11",
        b: "armv7-a",
        body: "Thumb-2: Thumb gains 4-byte instructions, so nearly all code can be Thumb at almost full speed; ARMv6 Thumb was 2-byte only (except Thumb-2 in ARM1156).\n\nSIMD: NEON, 128-bit vectors, replaces the 32-bit ARMv6 SIMD as the main vector unit. Floating point: VFPv3 with 32 double registers.\n\nProfiles: from ARMv7 the architecture splits into A, R and M; ARM11 predates that split.",
    },
    Diff {
        a: "armv7-a",
        b: "armv8-a",
        body: "Width: a new 64-bit state, AArch64, with its own instructions (A64) next to the 32-bit state, now called AArch32.\n\nRegisters: 15 general registers of 32 bits (`r0`-`r14`, plus `pc` as `r15`) become 31 of 64 bits (`x0`-`x30`); the program counter is no longer a general register, and there is a zero register.\n\nInstructions: A64 is fixed 4 bytes, with no Thumb and no condition on every instruction (only conditional selects and branches); no `ldm`/`stm`, but `ldp`/`stp` load or store a pair.\n\nPrivilege: exception levels EL0 to EL3 replace the old processor modes.",
    },
    Diff {
        a: "armv8-a",
        b: "armv9-a",
        body: "Same instructions: ARMv9-A is AArch64; ARMv8-A programs run unchanged.\n\nRequired: SVE2 scalable vectors (optional in v8), on top of everything up to ARMv8.5-A.\n\nNew: the Realm Management Extension (confidential computing), and in later point versions SME for matrix math and more memory-safety features. Many v9 cores drop AArch32 altogether.",
    },
    Diff {
        a: "cortex-m",
        b: "cortex-r",
        body: "Instructions: Cortex-M runs only Thumb; Cortex-R runs A32 and Thumb, like an application core.\n\nPerformance: Cortex-R cores are larger and faster, with caches and tightly coupled memory; most Cortex-M cores have no cache.\n\nSafety: Cortex-R can run two cores in lockstep; on Cortex-M that is rare.\n\nInterrupts: Cortex-M's NVIC calls an ordinary C function; Cortex-R uses the classic exception modes, made predictable. Neither has an MMU (except R82).",
    },
    Diff {
        a: "cortex-r",
        b: "armv7-a",
        body: "Memory: Cortex-R has a memory protection unit, regions with fixed rights, no address translation; Cortex-A has an MMU with virtual memory, which Linux, Android and Windows need.\n\nTiming: Cortex-R aims at a guaranteed worst case, Cortex-A at the best average.\n\nInstructions: both run A32 and Thumb-2 (ARMv7); Cortex-A adds NEON on most cores.",
    },
    Diff {
        a: "cortex-m",
        b: "armv7-a",
        body: "Instructions: Cortex-M is Thumb only, with a subset in ARMv6-M; Cortex-A runs A32 and Thumb-2, and from ARMv8 64-bit A64.\n\nMemory: no MMU on Cortex-M, so no virtual memory and no Linux or Windows; Cortex-A has one.\n\nSize: a Cortex-M0+ is a few tens of thousands of gates and runs on microwatts; a Cortex-A core is many times larger, with caches and out-of-order execution in the big ones.",
    },
];

static RISCV_DIFFS: [Diff; 3] = [
    Diff {
        a: "rv32i",
        b: "rv32e",
        body: "Registers: 32 (`x0`-`x31`) become 16 (`x0`-`x15`). The instructions are the same.\n\nCalling convention: ilp32 becomes ilp32e, with fewer argument and saved registers and a 4-byte stack alignment, so the two cannot call each other's code as it is.\n\nExtensions: F, D and others are not used with E in practice; M and C are.",
    },
    Diff {
        a: "rv32i",
        b: "rv64gc",
        body: "Width: registers and addresses go from 32 to 64 bits; new instructions work on 32-bit values (`addw`, `sllw`) and 64-bit loads and stores (`ld`, `sd`) appear.\n\nExtensions: RV64GC fixes the set (M, A, F, D, C, Zicsr, Zifencei); on RV32 each chip picks its own.\n\nUse: RV32 is mostly bare-metal microcontrollers; RV64GC with an MMU is what Linux distributions require.",
    },
    Diff {
        a: "rv64gc",
        b: "profiles",
        body: "Same base: a profile is RV64GC plus more required extensions, not a different ISA.\n\nRVA22 adds bit manipulation (Zba, Zbb, Zbs), cache-block operations and others; RVA23 adds the V vector extension and the hypervisor extension.\n\nA distribution built for RVA23 (Ubuntu 25.10 and later) does not run on a plain RV64GC board; one built for RV64GC runs on both.",
    },
];

static MIPS_DIFFS: [Diff; 3] = [
    Diff {
        a: "mips-i",
        b: "mips-iii",
        body: "Width: 32-bit registers become 64-bit, with `d` instructions for 64-bit work (`daddu`, `dsll`, `ld`, `sd`).\n\nFloating point: 16 double registers (pairs of 32-bit ones) become 32 real 64-bit registers.\n\nPipeline: the load delay slot, removed in MIPS II, stays gone; the branch delay slot stays. MIPS IV adds conditional moves.",
    },
    Diff {
        a: "mips-iii",
        b: "mips32-64",
        body: "Names: numbered versions I to V become two architectures by width, MIPS32 and MIPS64, each with releases.\n\nPrivileged part: the system control registers (CP0) are standardized; before, each chip had its own.\n\nAdded over the releases: bit-field instructions (`ext`, `ins`), microMIPS, virtualization, the MSA SIMD extension. User programs for MIPS III still run on MIPS64.",
    },
    Diff {
        a: "mips32-64",
        b: "r6",
        body: "Compatibility: broken on purpose. Release 6 programs do not run on R5 or earlier, nor the other way round.\n\nBranches: compact branches with no delay slot are added; the branch-likely instructions are removed.\n\nRemoved or moved: `lwl`/`lwr` and their stores (unaligned access is simply allowed now), the HI/LO multiply registers (`mul`, `muh` write a general register), and several re-encoded instructions.",
    },
];

static POWER_DIFFS: [Diff; 3] = [
    Diff {
        a: "power1",
        b: "powerpc",
        body: "Width: POWER is 32-bit only; PowerPC defines 32 and 64-bit versions.\n\nInstructions: some POWER instructions are dropped (string, multiply-quotient register MQ), others added (single-precision floating point, `fres`); a few are renamed.\n\nMulticore: PowerPC adds a weakly ordered memory model with `sync` and load-reserve/store-conditional (`lwarx`, `stwcx.`) for multiprocessor use.",
    },
    Diff {
        a: "powerpc",
        b: "power-isa-2",
        body: "Specification: separate PowerPC and POWER documents become one Power ISA, in books.\n\nSplit: Book III-S (servers, hashed page table) and Book III-E (embedded, software TLB) are two system-level variants under one user instruction set.\n\nAdded: VSX vector-scalar instructions (POWER7), transactional memory (POWER8), and a practical little-endian mode that Linux ppc64le is built on.",
    },
    Diff {
        a: "power-isa-2",
        b: "power-isa-3",
        body: "Memory: a radix (tree) page table is added next to the hashed one (3.0).\n\nInstructions: 8-byte prefixed instructions with 34-bit constants (3.1), the first break from fixed 4-byte instructions; MMA matrix-multiply (3.1); new vector instructions (3.0).\n\nLicence: royalty-free for anyone from 3.0B (2019).\n\nRemoved: transactional memory, dropped after POWER9.",
    },
];

static SPARC_DIFFS: [Diff; 3] = [
    Diff {
        a: "v7",
        b: "v8",
        body: "Arithmetic: integer multiply and divide instructions (`umul`, `smul`, `udiv`, `sdiv`) replace the multiply-step routines.\n\nFloating point: quad precision is defined.\n\nStandard: V8 becomes IEEE 1754-1994. Everything else, register windows and delay slots included, is unchanged.",
    },
    Diff {
        a: "v8",
        b: "v9",
        body: "Width: registers and addresses go from 32 to 64 bits.\n\nFloating point: 32 double-precision registers instead of 16.\n\nNew: branches with prediction hints and on register contents (`brz`), conditional moves, compare-and-swap (`casa`), data in either byte order, and a cleaner trap model with several trap levels. V8 programs still run.",
    },
    Diff {
        a: "v9",
        b: "oracle-sparc",
        body: "Privilege: a hyperprivileged level is added above the operating system, for Logical Domains.\n\nInstructions: cryptography (AES, SHA, and others), and in the M7 and M8 data-analytics and memory-tagging features.\n\nDesign: many threads per core (4 in T1, 8 in M8) instead of a few fast cores; the instruction set seen by user programs is still V9.",
    },
];

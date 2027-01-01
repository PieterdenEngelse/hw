//! Terms a lesson text can link: `[[as]]` in a section body renders `as` as
//! a link that opens this modal; `[[register|the processor's own variables]]`
//! shows the text after `|` as the link. Bodies use the same `backticks` and blank
//! lines as lesson text.

pub struct Term {
    pub key: &'static str,
    pub title: &'static str,
    pub body: &'static str,
    /// The link text is code (`as`), not a prose word (label).
    pub mono: bool,
}

static TERMS: [Term; 99] = [
    Term {
        key: "as",
        title: "as - the GNU assembler",
        body: "Turns assembly text into machine code, the bytes the processor runs. Its output is an object file: machine code, but not yet a program Linux can start - that is the linker's job (`ld`).\n\nThe Run button calls it as `as prog.s -o prog.o`. The Arm course needs a version built for Arm, with a longer name; the table says what to install on each system and what the program is called there.",
        mono: true,
    },
    Term {
        key: "ld",
        title: "ld - the GNU linker",
        body: "Makes a program from the object file `as` wrote: it gives every label its final address, sets `_start` as the place to begin, and writes a file Linux can load and run. A bigger program has many object files and libraries; `ld` joins them into one.\n\nThe Run button calls it as `ld prog.o -o prog`. It comes in the same package as `as`; the table says what to install on each system and what the Arm version is called there.",
        mono: true,
    },
    Term {
        key: "qemu",
        title: "qemu - running another processor's programs",
        body: "An emulator: it imitates a processor in software. Its user-mode programs run a single Linux program built for another processor - `qemu-aarch64 prog` runs an Arm program on a PC, translating each Arm instruction into the PC's own and passing system calls on to the real kernel. That is slower than the real processor, but for small programs it does not show.\n\nWhat it is used for: running and testing programs for a processor you do not have, as the Arm course does; developing for a board (a Raspberry Pi, a router, a phone chip) before or without the hardware; debugging, since `qemu-aarch64 -g 1234 prog` waits for [[gdb]] to connect and step through the program; building and testing containers for other processors, which Docker does through qemu; and, in system mode (`qemu-system-x86_64`, `qemu-system-aarch64`), running a whole operating system as a virtual machine - near full speed with [[kvm|KVM]] when guest and host processor are the same kind. The Android emulator is built on it.\n\nThe Arm course runs its programs this way. The package is `qemu-user` on Debian, Ubuntu, Fedora and Arch, `qemu-linux-user` on openSUSE, and `qemu` on NixOS. Windows has no user-mode qemu: there it runs inside WSL.",
        mono: true,
    },
    Term {
        key: "kvm",
        title: "KVM - the processor running a virtual machine itself",
        body: "Kernel-based Virtual Machine: a part of the Linux kernel that lets a program use the processor's virtualization support (Intel VT-x, AMD-V, and its Arm equivalent). With it, the instructions of a virtual machine are not imitated one by one, as an emulator does; the real processor runs them directly, and steps in only when the guest touches hardware or its own memory setup. [[qemu]] supplies the virtual disks, screen and network around it.\n\nThat only works when guest and host are the same kind of processor - an x86-64 system on an x86-64 PC. An Arm system on a PC still needs qemu's emulation, which is many times slower.\n\nKVM is Linux only. It needs virtualization switched on in the BIOS/UEFI, and access to `/dev/kvm` (the `kvm` group on most distributions; `lsmod | grep kvm` shows whether it is loaded). On NixOS it is on by default where the processor supports it. Windows has its own equivalent, Hyper-V, which WSL runs on and which qemu can use with `-accel whpx`.",
        mono: false,
    },
    Term {
        key: "binutils",
        title: "binutils - the GNU tools for programs",
        body: "The package with the GNU assembler [[as]], the linker [[ld]] and their helpers: `objdump` shows the instructions in a program, `nm` its labels, `readelf` its layout, `strip` removes what a running program does not need. Every Linux distribution has it, often already installed, since compilers need it too.\n\nThe ordinary package builds programs for the computer's own processor. For another processor there is a separate version, a [[cross-binutils|cross binutils]], one per target. The table gives the names per distribution for x86-64 and AArch64; the Tools page on the Linux page lists the cross tools of every processor family.",
        mono: false,
    },
    Term {
        key: "cross-binutils",
        title: "Cross binutils - tools for another processor",
        body: "A version of [[binutils]] that runs on one processor but builds programs for another: on a PC, building a program for an Arm, RISC-V or any other processor needs an `as` that understands that processor's instructions and an `ld` that writes programs for it. There is one cross binutils per target processor, and its programs carry the target in their name - `aarch64-linux-gnu-as`, `riscv64-linux-gnu-as`, `s390x-linux-gnu-as` - so several can sit beside the ordinary ones.\n\nWhat it builds does not run on the PC itself; [[qemu]] runs it. On an Arm computer (a Raspberry Pi, an Apple or Snapdragon machine running Linux) it is the other way round: the ordinary binutils builds Arm programs, and x86-64 programs need the cross version. The Tools page on the Linux page lists the cross tools of all nine processor families; the table gives the packages per distribution for x86-64 and AArch64, the two the courses here use.",
        mono: false,
    },
    Term {
        key: "bubblewrap",
        title: "bubblewrap (bwrap) - a sandbox for one program",
        body: "A small program that starts another one in a sandbox: it gets its own view of the file system, with only the folders bubblewrap lets through, and can be cut off from the network. It uses the Linux kernel's namespaces, so it needs no administrator rights. Flatpak runs its apps with it.\n\nThis app runs every step of Run - the assembler, the linker and the program - inside `bwrap`, with the home folder hidden, so that an exercise cannot read or damage your files. Without it, Run refuses and the Assem page says it is missing.\n\nThe package is `bubblewrap` on Debian, Ubuntu, Fedora, RHEL, Arch, openSUSE and NixOS. It is Linux only: on Windows the app and bubblewrap run inside WSL.",
        mono: false,
    },
    Term {
        key: "signal",
        title: "Signal - Linux interrupting a program",
        body: "A message the Linux kernel delivers to a program, by number. Some come from outside: Ctrl+C in a terminal sends `SIGINT` (2), `kill` sends `SIGTERM` (15), `kill -9` sends `SIGKILL` (9), which cannot be refused. Others report what the program itself did wrong: `SIGSEGV` (11), a [[segfault|segmentation fault]]; `SIGILL` (4), an instruction the processor does not know; `SIGFPE` (8), a division by zero on x86-64; `SIGBUS` (7), a bad memory access of another kind.\n\nA program can install a handler for most signals; an assembly program that does not is ended by the default action, and then has no exit code. A shell shows 128 + the number instead: 130 after Ctrl+C, 139 after a segmentation fault. `kill -l` lists them all.\n\nWindows has no signals: a crash there is an exception with a code of its own, such as `C0000005`.",
        mono: false,
    },
    Term {
        key: "segfault",
        title: "Segmentation fault - a bad memory access",
        body: "What Linux calls it when a program reads or writes memory it has no right to: an address that belongs to nothing (0 is the classic, a pointer never set), memory that is read-only (writing into the program's own instructions or into `.rodata`), or running into the end of the stack. The processor stops at that instruction and the kernel ends the program with [[signal]] 11, `SIGSEGV`. A shell reports exit code 139 and prints \"Segmentation fault\".\n\nIn assembly the usual causes are a register holding a number where an address was meant, a load or store with the wrong offset, a missing exit system call (the processor runs on past the program's end into whatever follows), and a `ret` after the stack was not restored. [[gdb]] shows the instruction at fault.\n\nOn Windows the same mistake is an access violation, exception `C0000005`.\n\nThe name is older than today's memory: it comes from [[segmentation]], memory divided into segments.",
        mono: false,
    },
    Term {
        key: "segmentation",
        title: "Segmentation - memory in segments, and where the fault got its name",
        body: "An old way of dividing memory into pieces, segments, each with a start address, a size and access rights. It gave the segmentation fault its name: an access outside a segment, or against its rights, was a segmentation violation - `SIGSEGV`, signal 11.\n\nThe 8086 of 1978 had segment registers - `cs` for code, `ds` for data, `ss` for the stack, `es` - and formed an address as segment times 16 plus an offset, to reach 1 MiB with 16-bit registers in pieces of 64 KiB. The 286 and 386 added sizes and rights to each segment, and the processor stopped a program that crossed them.\n\nToday memory is divided into pages instead (paging): pieces of 4 KiB, each mapped by the kernel's [[page-table|page tables]] to real memory, with its own rights - readable, writable, executable. A bad access is a page fault; when the kernel finds the address belongs to nothing or the rights forbid it, it sends the same signal 11, so the old name stayed. In 64-bit mode x86-64 ignores segments, except that `fs` and `gs` still carry a start address, used for each thread's own data (`fs` on Linux, `gs` on Windows). AArch64, RISC-V and the other newer families never had segments.",
        mono: false,
    },
    Term {
        key: "page-table",
        title: "Page tables - the map from a program's addresses to RAM",
        body: "The kernel's map from the addresses a program uses (virtual addresses) to real places in RAM (physical addresses), page by page of 4 KiB. Every process has its own, so two programs can both use address `0x400000` and reach different memory, and neither can reach the other's.\n\nEach entry holds the physical page and its rights: present or not, writable, reachable from user programs, executable (the NX bit). On x86-64 the map is a tree of four levels - five on the newest processors - each table one page of 512 entries; the address of the top table is in the system register `cr3` (on AArch64 `TTBR0_EL1`), which only the kernel may set. The processor walks the tree on every access, so it keeps recent translations in a small cache of its own, the [[tlb|TLB]].\n\nWhen an entry is missing or forbids the access, the processor stops with a [[page-fault|page fault]] and the kernel decides. Often it is fine: a page not loaded from disk yet, memory handed out only when first touched, a shared page copied on first write. Only when the address belongs to nothing, or the rights really forbid it, does the program get signal 11, a segmentation fault. Linux and Windows both work this way.",
        mono: false,
    },
    Term {
        key: "address-space",
        title: "Address space - a process's own map of memory",
        body: "Every process sees memory as one long row of addresses, from 0 up to a limit, all its own: its address space. Which parts of that row exist, and where in RAM each part really is, the kernel decides, page by page, in the process's [[page-table|page tables]]. Two processes can both use address `0x404000` and reach different RAM.\n\nA Linux program on x86-64 has 128 TiB of addresses (47 bits; the upper half belongs to the kernel), AArch64 usually 256 TiB (48 bits). Most of it is empty. Typically used, from low to high: the program's code, its data and `.bss`, the heap, shared libraries, and near the top the stack, which grows down. Reading an address in an empty part ends in a [[segfault|segmentation fault]].\n\nOn Linux, `cat /proc/self/maps` shows the address space of the `cat` itself, one line per region with its rights (r, w, x); `/proc/<number>/maps` that of any process you own, and `pmap` the same more readably. On Windows, Sysinternals' VMMap shows it; a Linux program in WSL has a Linux address space and `/proc` as on Linux.",
        mono: false,
    },
    Term {
        key: "load",
        title: "Load - copying a value from memory into a register",
        body: "An instruction that reads bytes from memory into a register. On x86-64 it is `mov rax, [rbx]` (8 bytes from the address in `rbx`), on AArch64 `ldr x0, [x1]`, on RISC-V `ld a0, 0(a1)`, on PowerPC `ld 3, 0(4)`, on s390x `lg %r2, 0(%r3)`, on MIPS `lw $t0, 0($a0)`, on LoongArch `ld.d $a0, $a1, 0`. Smaller loads read a byte, half or word and fill the rest of the register with zeros or with the sign bit: `movzx`/`movsx` on x86, `ldrb`/`ldrsb` on Arm, `lbu`/`lb` on RISC-V and MIPS.\n\nThe address is virtual: the processor translates it ([[paging]]), checks that the page may be read, and takes the bytes from the nearest [[cache]] that has them - about 4 cycles from L1, hundreds from [[memory|RAM]]. A fast core starts later instructions meanwhile, as long as they do not need the value.\n\nOn AArch64, RISC-V, MIPS, PowerPC and LoongArch - load-store architectures - only loads and [[store|stores]] touch memory; arithmetic works on registers alone. x86 and s390x can also take one operand straight from memory, as in `add rax, [rbx]`, which the core splits into a load and an add.",
        mono: false,
    },
    Term {
        key: "store",
        title: "Store - copying a value from a register into memory",
        body: "An instruction that writes a register's bytes to memory. On x86-64 it is `mov [rbx], rax`, on AArch64 `str x0, [x1]`, on RISC-V `sd a0, 0(a1)`, on PowerPC `std 3, 0(4)`, on s390x `stg %r2, 0(%r3)`, on MIPS `sw $t0, 0($a0)`, on LoongArch `st.d $a0, $a1, 0`. Smaller stores write only the lowest byte, half or word of the register: `mov [rbx], al` on x86, `strb w0, [x1]` on Arm, `sb` on RISC-V and MIPS.\n\nThe address is translated like a [[load|load's]] ([[paging]]), and the page must be writable: a store to a read-only page - the program's own code, a constant string - ends in a [[segfault|segmentation fault]], or, on a copy-on-write page after `fork`, makes the kernel copy the page first. The core does not wait for the bytes to reach the [[cache]]: they wait in a store buffer and the program goes on, and a load of the same address soon after takes them straight from there.",
        mono: false,
    },
    Term {
        key: "paging",
        title: "Paging - how a program's addresses become places in RAM",
        body: "A program never sees real memory addresses. Every address it uses is virtual, and the processor translates it on every access, page by page of 4 KiB, using the kernel's [[page-table|page tables]]. Each process gets its own [[address-space|map]], so programs cannot reach each other's memory, and memory can be handed out, moved or kept on disk without the program noticing.\n\nWhat happens in `mov rax, [rbx]` (Arm: `ldr x0, [x1]`): the address in `rbx`, say `0x404000`, is virtual. The processor looks it up in the [[tlb|TLB]], its cache of recent translations, or else walks the page tables in memory itself; it finds the physical page and checks the rights. With the physical address it reads the 8 bytes - from the L1 [[cache]] if they are there, else L2, L3 or RAM - and writes them into `rax`. A [[store]], `mov [rbx], rax`, translates the same way, checks that the page is writable, and sends the bytes from the register to the cache.\n\nA page does nothing itself: memory only holds bytes, and the processor moves them, with [[load|loads]] and [[store|stores]]. When a translation fails, the access stops with a [[page-fault|page fault]] and the kernel takes over. Paging replaced [[segmentation]], the older way of dividing memory.",
        mono: false,
    },
    Term {
        key: "tlb",
        title: "TLB - the processor's cache of address translations",
        body: "The translation lookaside buffer: a small, fast table in each [[core]] that remembers recent translations from virtual page to physical page, with their rights. Walking the [[page-table|page tables]] takes four or five reads from memory; a TLB hit takes no extra time at all, and almost every access is one.\n\nThe letters, word by word. Translation: what it holds, translations from virtual addresses to physical ones. Lookaside: it is looked at on the side, beside the normal path - before going the long way through the page tables, the processor glances aside at this table, and only walks the tables if the answer is not there. Buffer: a small store kept close at hand. The name comes from IBM in the early 1970s, from the System/370 and its virtual memory; Intel, Arm and the others kept it, so every processor family calls it a TLB.\n\nIt is small: about 64 entries in the first level and a couple of thousand in the second on current cores, so it covers a few MiB with 4 KiB pages. A program that jumps around a lot of memory misses often; huge pages of 2 MiB or 1 GiB let one entry cover far more.\n\nWhen the kernel changes a page table, it must clear the stale entries (`invlpg` on x86-64), and on a switch to another process the map changes as a whole. Tags per process (PCID on x86-64, ASID on Arm) let entries of several processes stay side by side, so a switch need not empty it.",
        mono: false,
    },
    Term {
        key: "page-rights",
        title: "Page rights - who may read, write or run a page",
        body: "Every [[paging|page]] has rights - may it be read, written, its bytes run as instructions, and by user programs or only the [[kernel]] ([[user-mode|user mode and kernel mode]]). The kernel sets them, the processor checks them on every access, and the kernel handles it when a check fails.\n\nWho decides: the kernel, on the program's request. When a program starts, the kernel reads its file - an [[elf|ELF]] file on Linux, a [[pe|PE]] file (`.exe`) on Windows - which lists its [[section|sections]] with their rights: code readable and executable, [[rodata|.rodata]] read-only, [[data-section|.data]] and [[bss|.bss]] readable and writable. The [[stack]] gets read and write, not execute. While it runs, a program asks for memory with rights of its choice - [[mmap]] on Linux, as in `mmap(…, PROT_READ | PROT_WRITE, …)`, [[mmap|VirtualAlloc]] on Windows - and changes them with [[mprotect]] or [[mprotect|VirtualProtect]]. A [[jit|JIT]] does just that: it writes code into a page while it is writable, then makes it executable. The kernel keeps its own record of each region and what it allows, which Linux calls a [[vma|VMA]]; the page table entries follow from it.\n\nWhere they are stored: in bits of each [[page-table|page table]] entry. On x86-64, [[pte-flags|P]] (present: the page is in RAM, otherwise every access faults), [[pte-flags|R/W]] (writable, else read-only), [[pte-flags|U/S]] (user programs may use it, else only the kernel) and the [[nx-bit|NX bit]] (no instructions may be fetched from it). AArch64 has the same under other names: [[pte-flags|AP bits]] for read/write and user/kernel, [[nx-bit|UXN and PXN]] for no-execute for user and kernel. Each level of the tree has these bits, and the strictest wins.\n\nHow they are checked: on every load, store and instruction fetch the processor checks the rights while it translates the address. A translation from the [[tlb|TLB]] carries its rights along, so the check costs nothing extra.\n\nA violation is a [[page-fault|page fault]]: the processor stops the instruction and enters the kernel with [[fault-address|the address]] (`cr2` on x86-64, `FAR_EL1` on Arm) and [[fault-address|an error code]] - was the page present, was it a write, from user mode, an instruction fetch. The kernel compares that with its record. If the record allows it, it fixes things unnoticed: a [[copy-on-write]] page, read-only in the table but writable in the record, is copied and the copy made writable; a page not loaded yet, or [[swap|swapped]] out, is brought in. If the record forbids it - writing to code, running data, an address in no region at all - the program gets [[signal]] 11 on Linux, a [[segfault|segmentation fault]], or an [[access-violation|access violation]] on Windows.\n\nChanging rights takes care: after `mprotect` the kernel updates the entries and must clear the old translations from the TLB, on every core that runs the process, by sending each an [[interrupt]] - a [[tlb-shootdown|TLB shootdown]] - which is why it is relatively expensive. Newer systems add more: [[wx|W^X]] refuses pages that are both writable and executable, or allows them only by permission (strict on macOS on Apple Silicon and on OpenBSD); [[smep-smap|SMEP and SMAP]] (Arm: [[nx-bit|PXN]], [[smep-smap|PAN]]) stop even the kernel from running or reading user pages by accident; [[protection-keys|protection keys]] (Intel PKU) let a program switch rights on groups of pages itself, with one instruction and no [[system-call|system call]].",
        mono: false,
    },
    Term {
        key: "pte-flags",
        title: "Page table entry bits - what each flag means",
        body: "A page table entry on x86-64 is 64 bits: the number of the physical page, and flags around it. P (present): the page is in RAM; if 0, every access is a [[page-fault|page fault]], and the kernel may use the other 63 bits for itself - Linux notes there where a [[swap|swapped]] page went. R/W: writable, else read-only. U/S: user programs may use it, else only the [[kernel]]. A (accessed): set by the processor on every access. D (dirty): set on every write. G (global): the translation stays in the [[tlb|TLB]] when the process changes, for the kernel's own pages. PS: a huge page of 2 MiB or 1 GiB instead of 4 KiB. Bits 59-62: the [[protection-keys|protection key]]. Bit 63: [[nx-bit|NX]].\n\nThe kernel reads A and D back: pages not accessed lately are the ones to swap out, and only dirty pages must be written to disk first. AArch64's entries hold the same ideas: AP bits (read-only or not, user access or not), UXN and PXN (no execute), AF (the access flag), nG (not global), and an index into a table of memory types.",
        mono: false,
    },
    Term {
        key: "rodata",
        title: ".rodata - read-only data",
        body: "The [[section]] for data that never changes: strings, constants, tables. It is loaded into pages that may be read but not written - and on current Linux systems not run either. In GNU as: `.section .rodata`; NASM: `section .rodata`; on Windows the section is called `.rdata`.\n\nWriting to it is a [[segfault|segmentation fault]]. That is also why, in C, `char *s = \"hi\"; s[0] = 'H';` crashes: the string literal is in `.rodata`. Put a message for `write` here rather than in [[data-section|.data]], so a stray write cannot change it.",
        mono: true,
    },
    Term {
        key: "data-section",
        title: ".data - variables with a starting value",
        body: "The [[section]] for variables that start with a value, such as `count: .quad 5`: the values are stored in the program file and loaded into pages that may be read and written, not run. Each process gets its own copy - [[copy-on-write]] from the file's pages, so a page is copied only when the program first writes to it. GNU as: `.data`; NASM: `section .data`; MASM: `.data`. In C, a global variable with a starting value, `int count = 5;`, goes here. Variables that start at zero go in [[bss|.bss]] instead, which takes no room in the file.",
        mono: true,
    },
    Term {
        key: "bss",
        title: ".bss - variables that start at zero",
        body: "The [[section]] for variables that start at zero. Only its size is stored in the program file; when the program starts, the kernel gives it fresh pages full of zeros, and a page that is never touched uses no RAM at all. GNU as: `buf: .skip 64` after `.bss` reserves 64 bytes; NASM: `resb 64` in `section .bss`; MASM (32-bit `ml`): `.data?`, and in `ml64` a segment of its own. In C, a global variable without a starting value, or set to 0, goes here.\n\nThe name comes from an IBM assembler of the 1950s: Block Started by Symbol.",
        mono: true,
    },
    Term {
        key: "system-call",
        title: "System call - a program asking the kernel",
        body: "How a program asks the [[kernel]] for anything outside its own memory: write text, open a file, get memory ([[mmap]]), end. The program puts the call's number and arguments in registers and runs one instruction - `syscall` on x86-64, `svc #0` on Arm. The processor switches to [[user-mode|kernel mode]] and enters the kernel at the address the kernel chose; the kernel does the work and returns, with the result in `rax` or `x0` - a negative number means an error.\n\nOn Linux the numbers are fixed per processor family and never change: write is 1 on x86-64 and 64 on AArch64, exit 60 and 93. There are some 450. `strace ./prog` lists every system call a program makes. Windows changes its numbers between versions, so a Windows program calls functions in `kernel32.dll` and `ntdll.dll` instead, which make the call for it. A system call costs from a hundred nanoseconds upward.",
        mono: false,
    },
    Term {
        key: "access-violation",
        title: "Access violation - Windows' segmentation fault",
        body: "Windows' name for a memory access that is not allowed: exception `0xC0000005` (`STATUS_ACCESS_VIOLATION`). Its exception record says what was attempted - 0 a read, 1 a write, 8 an instruction fetch - and at which address.\n\nA program can catch it (structured exception handling, `__try` … `__except` in C). If it does not, Windows ends it with exit code 3221225477, which `cmd` shows as -1073741819, and Event Viewer logs an Application Error naming the program and the faulting module. On Linux the same mistake is a [[segfault|segmentation fault]], [[signal]] 11.",
        mono: false,
    },
    Term {
        key: "kernel",
        title: "Kernel - the core of the operating system",
        body: "The one program that runs in [[user-mode|kernel mode]], with full rights over the processor, memory and devices. It sets up the [[page-table|page tables]], shares the cores between threads ([[context-switch|context switch]]), and handles files, the network and devices. Every other program asks it for these through [[system-call|system calls]], and it is entered on every [[interrupt]] and fault.\n\nLinux is a kernel: a distribution puts the rest around it, so every distribution runs the same kernel, in versions and builds of its own - `uname -r` shows which. Windows' kernel is `ntoskrnl.exe`, macOS's is XNU. In WSL a real Linux kernel runs beside Windows'.",
        mono: false,
    },
    Term {
        key: "copy-on-write",
        title: "Copy-on-write - sharing a page until someone writes to it",
        body: "Two processes share one page, and it is copied only when one of them writes to it. After `fork`, which makes a child process as a copy of its parent, Linux does not copy the parent's memory: both share all its pages, marked read-only in both [[page-table|page tables]] while the kernel's own record ([[vma|VMA]]) still says writable. The first write to such a page is a [[page-fault|page fault]]; the kernel copies that one page, gives the writer the copy, writable, and lets the instruction run again. Pages nobody writes are never copied, so `fork` is fast even for a large program.\n\nThe same trick serves elsewhere: a file mapped privately ([[mmap]] with `MAP_PRIVATE`) is shared until written, and memory that has never been written points at one shared page of zeros. Windows has no `fork`, but maps the pages of programs and libraries copy-on-write too (`PAGE_WRITECOPY`). Some file systems, Btrfs and ZFS, use the same idea for files on disk.",
        mono: false,
    },
    Term {
        key: "elf",
        title: "ELF - the format of programs on Linux",
        body: "Executable and Linkable Format: how programs, libraries (`.so`) and object files (`.o`) are laid out on Linux, the BSDs and most other Unix systems. A file starts with the bytes `7f 45 4c 46` - `0x7f` and the letters ELF.\n\nTwo lists follow. The program headers are for the kernel: which parts of the file go where in memory, each with its rights - read, write, execute - from which it sets up the [[page-table|page tables]]. The section headers are for [[ld]] and debuggers: the [[section|sections]] such as `.text` and `.data`, which `ld` groups into those parts. `ld` writes the file; `readelf -l prog` shows the parts with their rights, `readelf -S prog` the sections, `objdump -d prog` the machine code. They come with `as` and `ld` in the binutils package on every distribution.",
        mono: false,
    },
    Term {
        key: "pe",
        title: "PE - the format of programs on Windows",
        body: "Portable Executable: how `.exe` and `.dll` files are laid out on Windows, since Windows NT in 1993; UEFI firmware uses it too. A file still starts with an MS-DOS header - the letters `MZ` and a tiny DOS program that prints \"This program cannot be run in DOS mode\" - and then the PE signature.\n\nIts [[section|sections]] - `.text` for code, `.rdata` for read-only data, `.data` - each carry flags for read, write and execute, from which Windows sets the pages' rights. An import table lists the functions the program uses from DLLs, such as `ExitProcess` from `kernel32.dll`; Windows fills in their addresses when it loads the program. `dumpbin /headers prog.exe` (Visual Studio) shows it all; on Linux `objdump -h prog.exe` reads PE files too.",
        mono: false,
    },
    Term {
        key: "section",
        title: "Sections - the parts of a program file",
        body: "A named part of a program file holding one kind of content: `.text` the code, readable and executable; `.rodata` read-only data such as strings and constants (`.rdata` on Windows); `.data` variables with a starting value, readable and writable; `.bss` variables that start at zero - it takes no room in the file, only its size is noted.\n\nIn assembly you choose the section with a directive: `.text`, `.data`, `.section .rodata`, `.bss` (NASM: `section .text`; MASM: `.code`, `.data`). [[ld]] joins the same-named sections of all object files and groups sections with the same rights into the parts the kernel loads, each in pages with those rights. That is why writing into `.rodata` or into your own code is a [[segfault|segmentation fault]]: the [[page-rights|page rights]] forbid it.",
        mono: false,
    },
    Term {
        key: "stack",
        title: "The stack - a function's scratch memory",
        body: "A region of memory for what functions need briefly: return addresses, saved registers, local variables, [[spilling|spilled]] values. It grows downwards from a high address; the stack pointer (`rsp`, `sp`) points at its top. `push` and `pop`, `call` and `ret` move it on x86-64; on Arm `bl` keeps the return address in `x30` and a function stores what it must on the stack itself.\n\nEvery thread has its own. On Linux the main thread's may grow to 8 MiB by default (`ulimit -s`), on Windows a thread gets 1 MiB unless the program asks for more. Below it lies a guard page: touching it is a [[page-fault|page fault]], after which the kernel grows the stack - or, at the limit, ends the program with a stack overflow ([[segfault|segmentation fault]] on Linux). Its pages are not executable ([[nx-bit|NX]]): code put on the stack, an old trick of attacks, cannot run there. Lesson 7 of each course, The stack and functions, uses it.",
        mono: false,
    },
    Term {
        key: "mmap",
        title: "mmap and VirtualAlloc - asking the kernel for memory",
        body: "`mmap(addr, length, prot, flags, fd, offset)` is the Linux system call that gives a process a new region of memory, in whole pages, with the rights in `prot`: `PROT_READ`, `PROT_WRITE`, `PROT_EXEC`. With `MAP_ANONYMOUS` the memory is new and zero; given a file, the file's bytes appear in memory and are read in by [[page-fault|page faults]] as they are touched. `malloc` uses it for large blocks; `munmap` gives memory back. In assembly it is system call 9 on x86-64 Linux, 222 on AArch64.\n\nOn Windows `VirtualAlloc(addr, size, type, protect)` does the same, with rights such as `PAGE_READWRITE` or `PAGE_EXECUTE_READ`; it can first reserve addresses and commit memory to them later. A file is mapped with `CreateFileMapping` and `MapViewOfFile`; `VirtualFree` gives memory back.",
        mono: true,
    },
    Term {
        key: "mprotect",
        title: "mprotect and VirtualProtect - changing a page's rights",
        body: "`mprotect(addr, length, prot)` changes the rights of pages a process already has: `PROT_READ`, `PROT_WRITE`, `PROT_EXEC` or none. The address must be at the start of a page. System call 10 on x86-64 Linux, 226 on AArch64. On Windows `VirtualProtect(addr, size, newProtect, &oldProtect)` does the same.\n\nWho uses it: a [[jit|JIT]] writes machine code into a page and then makes it executable; a garbage collector or debugger makes a page read-only to notice the next write, which arrives as a [[page-fault|page fault]]; a guard page with no rights at all catches a run past the end of a buffer. It is not free: the kernel updates the [[page-table|page table]] entries and must clear stale translations on every core (a [[tlb-shootdown|TLB shootdown]]). Systems with [[wx|W^X]] may refuse a page that is writable and executable at once.",
        mono: true,
    },
    Term {
        key: "vma",
        title: "VMA - the kernel's record of a memory region",
        body: "A virtual memory area: the Linux kernel's record of one region of a process's addresses - where it starts and ends, its rights, and what is behind it: a file and an offset, or anonymous memory, private or shared, growing downwards for a [[stack]]. A process has dozens of them, a large program thousands.\n\n`cat /proc/self/maps` lists them, one per line, with rights such as `r-xp` (read, execute, private); `/proc/<pid>/maps` shows another process's. The [[page-table|page table]] entries are filled in from the VMAs, mostly lazily, on [[page-fault|page faults]], and the VMA has the last word when the kernel decides about a fault: a write to a read-only entry in a writable VMA is [[copy-on-write]], one in a read-only VMA a [[segfault|segmentation fault]]. Windows keeps the same kind of record, a VAD (virtual address descriptor); Sysinternals' VMMap shows them.",
        mono: false,
    },
    Term {
        key: "nx-bit",
        title: "NX bit - pages that may not be run",
        body: "A bit in a [[page-table|page table]] entry meaning: no instructions may be fetched from this page. Before it, on x86 every page that could be read could also be run, so an attack could write machine code into a buffer on the [[stack]] and jump to it. AMD added the bit with AMD64 in 2003 (NX, no-execute), Intel followed (XD, execute disable), and Windows XP SP2 switched it on in 2004 under the name DEP, Data Execution Prevention. Since then data, stacks and the heap are not executable.\n\nAArch64 has two such bits: UXN (user execute never) and PXN (privileged execute never, for the kernel); its AP bits set read/write and user access. Attacks moved on to reusing pieces of the program's own code (return-oriented programming), which newer protections answer: shadow stacks (Intel CET), and pointer authentication and branch targets on Arm (PAC, BTI).",
        mono: false,
    },
    Term {
        key: "user-mode",
        title: "User mode and kernel mode - the processor's privilege levels",
        body: "The processor runs at one of at least two privilege levels. In kernel mode ([[cpl|ring 0]] on x86, [[exception-levels|EL1]] on Arm) everything is allowed: [[msr|system registers]], [[page-table|page tables]], [[port-io|devices]]. Programs run in user mode ([[cpl|ring 3]], [[exception-levels|EL0]]): a [[privileged-instr|privileged instruction]] there is stopped, and pages not marked for users (the [[page-rights|U/S bit]] on x86-64, the [[page-rights|AP bits]] on Arm) cannot be touched.\n\nUser mode becomes kernel mode only through fixed doors: a [[syscall-instr|system call]] (`syscall`, `svc`), an [[interrupt]], or a fault such as a [[page-fault|page fault]]. Each enters the kernel at an address the kernel chose; the kernel does its work and returns ([[syscall-instr|sysret]], [[iretq|eret]]). That is why a program must ask the kernel for everything outside its own memory. A [[vmx|hypervisor]], which runs virtual machines, adds a level below the kernel ([[exception-levels|EL2]] on Arm, [[vmx|VMX root mode]] on x86).\n\nThe words differ by who is speaking. Linux people mostly say userspace (often one word) and kernel space: a program runs in userspace, a [[kernel-driver|driver]] lives in kernel space, and the system call interface is the [[abi|userspace ABI]]. Windows' documentation says user mode and kernel mode. Intel's manuals say privilege level - ring 3 is formally [[cpl|CPL 3]], the current privilege level - and ring is the picture, still common for x86 and in the nicknames [[vmx|ring -1]], [[smm|-2]] and [[intel-me|-3]] for what runs below the kernel. Arm says [[exception-levels|exception levels]] (EL0-EL3), [[riscv-modes|RISC-V]] and [[mips-modes|MIPS]] modes, PowerPC and s390x [[ppc-states|problem state and supervisor state]]. All name the same two sides.\n\nx86 has four rings, but Windows and Linux use only 0 and 3; rings 1 and 2 stay unused. The 286 and 386 were designed with drivers between kernel and programs in mind, but the page tables know only two levels - the U/S bit says user or not, and rings 0, 1 and 2 all count as not - so rings 1 and 2 protect nothing of their own, and Intel's proposed simplified x86 (X86S) drops them. A higher ring is not more secure: ring 3 is the most restricted, so a program there can do the least harm; ring 0 the most powerful, so a bug there is the most dangerous. Windows' most protected place is below ring 0: with VBS (Virtualization-Based Security) Hyper-V runs a small secure kernel beside the normal one, which even ring 0 cannot reach, and Credential Guard keeps passwords there. Arm counts the other way round: a higher exception level does mean more privilege, EL3 being the firmware.",
        mono: false,
    },
    Term {
        key: "fault-address",
        title: "Fault address - what the processor reports on a page fault",
        body: "When a [[page-fault|page fault]] stops an instruction, the processor keeps the address that was being reached: in the register `cr2` on x86-64, `FAR_EL1` (Fault Address Register) on AArch64. With it comes why: on x86-64 an error code on the kernel's stack - was the page present, was it a write, from [[user-mode|user mode]], an instruction fetch, a reserved bit set; on AArch64 the register `ESR_EL1` (Exception Syndrome Register). The kernel reads both to decide what to do.\n\nWhen it ends the program, the address goes along: on Linux the [[signal]] carries it (`si_addr`), and the kernel log (`dmesg`, `journalctl -k`) shows a line such as `segfault at 0 ip … sp … error 6` - address 0, error 6 meaning a write from user mode to a page not present. On Windows the exception record holds the address and whether it was a read, a write or an execute.",
        mono: false,
    },
    Term {
        key: "tlb-shootdown",
        title: "TLB shootdown - clearing translations on every core",
        body: "Each core's [[tlb|TLB]] keeps translations of its own. When the kernel changes or removes a [[page-table|page table]] entry - [[mprotect]], `munmap`, a page [[swap|swapped]] out, a [[copy-on-write]] copy - other cores running threads of the same process may still hold the old one, and would keep using the old rights or the old page.\n\nSo the kernel clears its own entry (`invlpg` on x86-64) and sends an inter-processor [[interrupt]] to every other core concerned; each clears the entry and reports back, and the kernel waits for all. That takes microseconds and grows with the number of cores, which is why changing rights in a program with many threads is slow. AArch64 does it in hardware: a TLB invalidate instruction broadcast to all cores (`tlbi … is`). Newer AMD processors have a similar instruction (`invlpgb`).",
        mono: false,
    },
    Term {
        key: "interrupt",
        title: "Interrupt - stopping the processor to run the kernel",
        body: "A signal that makes a [[core]] stop what it is doing, save where it was, and run a handler in the kernel, then go on where it stopped. It comes from a device - the timer, a network card, a disk that has finished, a key pressed - or from another core: an inter-processor interrupt, as in a [[tlb-shootdown|TLB shootdown]]. The timer interrupt, many times a second, is how the kernel takes turns between threads ([[context-switch|context switch]]).\n\nRelated doors into the kernel: an exception, caused by the instruction itself - a [[page-fault|page fault]], division by zero - and a system call, entered on purpose. The kernel's table of handlers is the IDT on x86-64, the vector table at `VBAR_EL1` on Arm. On Linux `/proc/interrupts` counts them per core and device.",
        mono: false,
    },
    Term {
        key: "wx",
        title: "W^X - writable or executable, never both",
        body: "Write xor execute: a page may be writable or executable, but not both at once. A page that can be written and run invites attacks - get bytes into it, then jump there - so systems refuse such pages or allow them only with permission.\n\nOpenBSD enforces it strictly. On macOS on Apple Silicon a [[jit|JIT]] must ask for a special mapping (`MAP_JIT`) and switch a thread between writing and running it. Linux allows writable-and-executable pages by default; SELinux, on by default on Fedora and RHEL, can forbid them per program. Windows can forbid them per process (Arbitrary Code Guard). A JIT that respects W^X writes the code first and then changes the page to executable with [[mprotect]], or maps the same memory twice, once writable and once executable.",
        mono: false,
    },
    Term {
        key: "smep-smap",
        title: "SMEP and SMAP - keeping the kernel out of user pages",
        body: "Protections that stop the kernel itself from using user memory by mistake - mistakes an attack could exploit. SMEP (Supervisor Mode Execution Prevention, Intel 2012) forbids the kernel to run code from user pages, so a kernel bug cannot be steered into code an attacker put in user memory. SMAP (Supervisor Mode Access Prevention, 2014) forbids it even to read or write user pages, except where it opens the door on purpose: around copying data from or to a program (`stac` and `clac`).\n\nArm has the same as PXN (privileged execute never, a [[nx-bit|page table bit]]) and PAN (Privileged Access Never, ARMv8.1). Linux and Windows switch them on wherever the processor has them; nothing in a program changes.",
        mono: false,
    },
    Term {
        key: "protection-keys",
        title: "Protection keys - rights a program switches itself",
        body: "Intel's memory protection keys (MPK or PKU, from 2017's server processors; AMD from Zen 3): every [[page-table|page table]] entry carries a 4-bit key, so pages fall into 16 groups. A register per thread, `PKRU`, says for each group whether it may be read and written. The program changes that register itself with `wrpkru`, in [[user-mode|user mode]] - no system call, no [[tlb-shootdown|TLB shootdown]], and for the one thread only.\n\nThat makes it cheap to lock a region except for the moment it is needed: a [[jit|JIT]]'s code, or secrets such as keys in memory. On Linux `pkey_alloc` gets a key and `pkey_mprotect` gives pages one. Arm has a similar feature, POE (Permission Overlay Extension).",
        mono: false,
    },
    Term {
        key: "page-fault",
        title: "Page fault - an access the page tables do not allow",
        body: "When the processor translates an address and the [[page-table|page table]] entry is missing or forbids the access - writing to a read-only page, running code in a page that is not executable - it stops the instruction and hands control to the kernel: a page fault.\n\nMost page faults are normal, and the program never notices: a page of the program file not read from disk yet, memory that is handed out only when first touched, a page shared after `fork` that gets its own copy on the first write (copy-on-write), a page that was moved to [[swap]]. The kernel fixes the entry and the instruction runs again.\n\nOnly when the address belongs to nothing, or the rights really forbid it, does the kernel give up: on Linux the program gets signal 11, a [[segfault|segmentation fault]]; on Windows an access violation, `C0000005`. `perf stat` on Linux counts a program's page faults.\n\nAll of this is the processor and the kernel, so it is the same on every Linux distribution - NixOS, Debian, Ubuntu, Fedora, RHEL, Arch, openSUSE. What differs are settings and packages. Swap: Fedora uses zram, compressed swap in RAM, by default, Ubuntu a swap file, others a swap partition or none - that changes only where a swapped-out page goes. Whether the kernel uses 2 MiB pages by itself (transparent huge pages) is a build setting, shown in `/sys/kernel/mm/transparent_hugepage/enabled`. Five-level page tables need both the processor and the kernel to support them. `perf` is the package `linux-perf` on Debian, `linux-tools-generic` on Ubuntu, `perf` on Fedora, RHEL, Arch and openSUSE, and `linuxPackages.perf` on NixOS.\n\nOn Windows the processor does the same work, so [[page-table|page tables]], the [[tlb|TLB]] and page faults work alike, but the kernel is Windows' own: a fatal fault is an access violation, and Task Manager (the Page faults column under Details) and Performance Monitor show the counts. In WSL a Linux kernel runs, and the Linux rules apply.",
        mono: false,
    },
    Term {
        key: "swap",
        title: "Swapping - pages moved out of RAM to make room",
        body: "When RAM runs full, the kernel makes room by moving pages that have not been used for a while out to a swap area - a partition or file on disk, or compressed memory in RAM itself. Their [[page-table|page table]] entries are marked not present, with a note of where the page went. The program notices nothing until it touches such a page: then a [[page-fault|page fault]] stops it, the kernel reads the page back (perhaps moving another one out), fixes the entry, and the instruction runs again.\n\nA page read back from an SSD takes a fraction of a millisecond, from a hard disk several milliseconds - thousands to millions of times slower than RAM. When the programs in use need more than fits, the system spends its time moving pages back and forth (thrashing), and when both RAM and swap are full the kernel ends a process (Linux's OOM killer). Pages of a program's own file, its code, are never swapped: the kernel drops them and reads them from the file again. The name is older than paging: early systems swapped whole programs out.\n\nOn Linux `swapon --show` lists the swap areas, `free -h` shows how much is in use, and `vm.swappiness` (default 60) sets how readily the kernel swaps. The setup differs per distribution: Fedora uses zram, compressed swap in RAM, Ubuntu a swap file `/swap.img`, Debian and openSUSE usually a partition, Arch whatever you set up, NixOS `swapDevices` or `zramSwap.enable` in its configuration. Windows keeps its swap in `C:\\pagefile.sys` and compresses memory before it writes it out; WSL has a swap file of its own.",
        mono: false,
    },
    Term {
        key: "general-registers",
        title: "General registers - the ones for any number",
        body: "The registers a program does its ordinary work in: any of them can hold a number or an address, be added, compared, loaded from and stored to memory. x86-64 has 16 (`rax` … `r15`), AArch64 31 (`x0`-`x30`), RISC-V, MIPS, PowerPC and LoongArch 32 each.\n\nThe processor treats them alike; the calling convention gives them [[register-job|jobs]] by agreement - which hold a function's arguments and result, which a function must leave as it found them, which holds the system call number. A few keep a role from the hardware too: on x86 `rcx` counts for `loop`, on AArch64 `x30` receives the return address.",
        mono: false,
    },
    Term {
        key: "special-registers",
        title: "Special registers - the processor's own state",
        body: "Registers with one fixed [[register-job|job]], which ordinary instructions use only indirectly or not at all: the program counter (`rip`, `pc`) with the address of the next instruction; the stack pointer (`rsp`, `sp`), on some processors a general register by convention instead; the flags (`rflags`, `PSTATE`, `CPSR`) that a comparison sets and a conditional branch reads; and registers for the link (return address), loop count or thread pointer on some families.\n\nBeyond these, every processor has system registers a program cannot touch: page tables, interrupt settings, the current privilege level. Only the kernel reads and writes them.",
        mono: false,
    },
    Term {
        key: "vector-registers",
        title: "Floating-point and vector registers - wide registers apart",
        body: "A second set of registers, separate from the general ones, for numbers with a fraction (floating point) and for vectors: several numbers packed side by side, so one instruction adds four or eight pairs at once (SIMD). x86-64 has `xmm0`-`xmm15` (128 bits), widened to `ymm` (256) and `zmm` (512); AArch64 `v0`-`v31` (128), with SVE's `z` registers of a length the chip chooses; RISC-V `f0`-`f31` and the V extension's `v0`-`v31`.\n\nThey have their own load, store and arithmetic instructions. Video, audio, graphics, compression and machine learning spend most of their time in them; the beginner courses here do not use them.",
        mono: false,
    },
    Term {
        key: "label",
        title: "Label - a name for an address",
        body: "A name followed by a colon, such as `_start:` or `msg:`. It stands for the address of whatever comes after it: an instruction or data. A label is not an instruction and takes no space in the program.\n\nInstructions use labels instead of numbers: a branch or jump goes to a label, and a load reads the data at one. `as` notes where each label is, and `ld` gives it its final address. `.globl name` makes a label visible to `ld`; `_start` needs that, because the program begins there.",
        mono: false,
    },
    Term {
        key: "register",
        title: "Registers - the processor's own variables",
        body: "A register is a small storage place inside the processor itself. It holds one number - here 64 bits - and the processor reads and writes it at once, much faster than memory. Most instructions work on registers: a number in memory is loaded into one first.\n\nArm (AArch64) has 31 general registers, `x0` to `x30`. x86-64 has 16: `rax`, `rbx`, `rcx`, `rdx`, `rsi`, `rdi`, `rbp`, `rsp` and `r8` to `r15`. Some have a fixed job, such as holding the system call number; each register's own link says which.\n\nA register is never defined or declared, as a variable in other languages is: the registers are part of the processor, always there, with fixed names. You use one by writing its name - `mov x0, #42` (Arm) or `mov rdi, 42` (x86-64) puts a value in it, and that is all. There is no type either: a register holds 64 bits, and the instruction decides whether they mean a number, an address or a character. Which register holds what is up to you; a comment such as `// x19 = counter` is the only name it gets.\n\nA variable with a name you choose lives in memory, in the data section. A program file has sections, each a part with its own kind of content: lines after `.text` go into the code section, lines after `.data` into the data section. When Linux starts the program it puts both in memory; the code can only be run, not changed, while the data can be read and changed. A variable there is a [[label]], then its size and starting value. `count: .quad 0` reserves 8 bytes holding 0; `.byte` is 1 byte, `.short` 2, `.long` 4, and `.ascii` holds a text. `.word` differs: 4 bytes on Arm, where a word is 32 bits, but 2 bytes on x86-64, which kept the 16-bit word of the 8086 from 1978. Space without a starting value goes in `.bss`: `buf: .skip 64` reserves 64 zero bytes. On Arm an instruction calculates only with registers: load the variable into a register, work there, store it back. x86-64 can take one operand straight from memory (`add rax, [rip + b]`), but never two. Lesson 4, Memory: load and store, shows how.",
        mono: false,
    },
    Term {
        key: "x0",
        title: "x0 - Arm register 0",
        body: "The first general register, 64 bits. A Linux system call reads its first argument from `x0` and puts the result back in it: for exit the exit code goes in, for write the number of bytes written comes out (negative on an error). In function calls it carries the first argument and the return value too. `w0` is its lower 32 bits.",
        mono: true,
    },
    Term {
        key: "x1",
        title: "x1 - Arm register 1",
        body: "The second argument of a system call or a function call. For write it holds the address of the bytes to write. `w1` is its lower 32 bits.",
        mono: true,
    },
    Term {
        key: "x2",
        title: "x2 - Arm register 2",
        body: "The third argument of a system call or a function call. For write it holds how many bytes to write. `w2` is its lower 32 bits.",
        mono: true,
    },
    Term {
        key: "x8",
        title: "x8 - Arm register 8",
        body: "Linux on Arm reads the system call number from `x8` when `svc #0` runs: 93 is exit, 64 is write. Outside a system call it is an ordinary register.",
        mono: true,
    },
    Term {
        key: "x30",
        title: "x30 - the link register",
        body: "Also called `lr`. `bl` (branch with link) jumps to a function and puts the address to come back to in `x30`; `ret` jumps back to it. Because the next `bl` overwrites it, a function that calls another saves `x30` on the stack first (the stack lesson).",
        mono: true,
    },
    Term {
        key: "rax",
        title: "rax - x86 register A",
        body: "The accumulator, once the register for arithmetic. Linux reads the system call number from `rax` when `syscall` runs (60 is exit, 1 is write) and puts the result back in it. A function returns its value in `rax`. `eax` is its lower 32 bits, `ax` 16, `al` 8.",
        mono: true,
    },
    Term {
        key: "rbx",
        title: "rbx - x86 register B",
        body: "A general register with no job in a system call. In function calls it is callee-saved, on Linux and Windows alike: a function that uses it puts the old value back before it returns. `ebx` is its lower 32 bits.",
        mono: true,
    },
    Term {
        key: "rcx",
        title: "rcx - x86 register C",
        body: "The counter, once used by loop instructions. `syscall` overwrites it (with the address to come back to), so its value does not survive a system call. In function calls it is the fourth argument on Linux and the first on Windows. `ecx` is its lower 32 bits.",
        mono: true,
    },
    Term {
        key: "rdx",
        title: "rdx - x86 register D",
        body: "The third argument of a Linux system call: for write, how many bytes. In function calls it is the third argument on Linux and the second on Windows. `mul` and `div` also use it for the upper half of a double-size number. `edx` is its lower 32 bits.",
        mono: true,
    },
    Term {
        key: "rsi",
        title: "rsi - source index",
        body: "The second argument of a Linux system call: for write, the address of the bytes. In function calls it is the second argument on Linux; on Windows it is callee-saved. Its name comes from string instructions, which read from the address in `rsi`.",
        mono: true,
    },
    Term {
        key: "rdi",
        title: "rdi - destination index",
        body: "The first argument of a Linux system call: the exit code for exit, where to write (1 is the screen) for write. In function calls it is the first argument on Linux; on Windows it is callee-saved. Its name comes from string instructions, which write to the address in `rdi`.",
        mono: true,
    },
    Term {
        key: "proc",
        title: "PROC - a procedure in MASM",
        body: "MASM's mark for a function, which it calls a procedure: `name PROC` starts it, `name ENDP` ends it. Between them is the function's code, ending with `ret`; `call name` runs it. PROC itself writes no instruction.\n\nWhat it adds over a plain label: a label inside is local to the procedure, so two procedures can each have a `next:` (`next::` with two colons is visible everywhere); and the name is marked as code, so the linker and a debugger know it is a function. `EXTERN name:PROC` declares such a function from another file.\n\nOptions after PROC go further. In 32-bit MASM (`ml`) a calling convention and parameters, as in `add2 PROC C a:DWORD, b:DWORD`, make MASM write the stack setup itself, and `USES ebx` saves and restores a register. `ml64` leaves the stack to you; there `PROC FRAME` asks for the unwind data Windows needs to walk the stack.\n\nGNU as has no such pair: a label plus `.type name, @function` and `.size name, . - name` say the same. NASM uses a plain label, or macros.",
        mono: true,
    },
    Term {
        key: "chip",
        title: "Chip - a piece of silicon with circuits on it",
        body: "A chip, or die, is a flat piece of silicon about the size of a fingernail, with billions of transistors and the wires between them made on its surface, the smallest parts a few nanometres wide. It sits in a package, the black or metal square you see, whose pins or pads connect it to the board.\n\nA processor's [[core|cores]], their registers and their [[cache|caches]] are on a chip; [[memory|RAM]] is on chips of its own, on memory modules beside it (in phones and Apple's Macs, in the same package). One package can hold several chips: AMD's Ryzen and EPYC have one or more chips with cores (chiplets) and a chip for memory and I/O. One chip can also hold more than a processor: a system on a chip (SoC), as in phones and Apple's M chips, has the graphics processor, video units and memory controller beside the cores.\n\nA chiplet is a part of a processor, not a kind of processor: the processor is defined by what it does, running instructions; a chiplet by how it is built. On its own a chiplet usually cannot run anything. An AMD Ryzen 9 9950X has two core chiplets (CCDs), each with 8 cores, their L1 and L2, and 32 MiB of L3, and an I/O chip (IOD) with the memory controller, PCIe, USB and small graphics but no cores. A core chiplet cannot reach RAM, the I/O chip has no cores; only the three together, in one package, are a 16-core processor.\n\nWhy build it that way: a large chip is more likely to have a defect somewhere, and then the whole chip is lost; small chiplets fail less often. And each part can be made on the process that suits it, the cores on the newest and most expensive, the I/O chip on a cheaper one. The price: a core on one chiplet that reads data cached on the other goes through the I/O chip, which takes longer - so the L3 is shared within a chiplet, not across the whole processor.",
        mono: false,
    },
    Term {
        key: "cluster",
        title: "Core clusters and NUMA - which cores are near each other",
        body: "To a program, all cores of a processor look alike, but they are not equally close. Cores that share an L3 [[cache]] form a cluster: AMD calls it a CCX (on current Ryzen one per core [[chip|chiplet]], 8 cores), Arm and Intel's efficiency cores group cores in clusters of 2 to 4 that share an L2. Two [[thread|threads]] exchanging data are fastest in one cluster; across clusters the data travels between chiplets or across the chip, which takes noticeably longer.\n\nA server with two processor sockets goes one step further: each processor has its own [[memory|RAM]], and reading the other socket's RAM is slower. Each socket with its RAM is a NUMA node (non-uniform memory access); large processors such as AMD's EPYC can split themselves into several. The operating system knows this layout and tries to keep a program's threads and memory together.\n\nOn Linux, `lscpu -e` lists every core with the L3 it shares, and `lstopo` (package `hwloc` on Debian, Ubuntu, Fedora, Arch, openSUSE and NixOS) draws the whole tree: package, NUMA node, L3, cores, threads. On Windows, Task Manager shows NUMA nodes (right-click the CPU graph), and Sysinternals' `coreinfo` shows which cores share which cache.",
        mono: false,
    },
    Term {
        key: "core",
        title: "Processor core - the part of a processor that runs a program",
        body: "A core reads instructions from memory, decodes them and executes them, one program's instructions after another. It has everything that takes: its own [[register-file|register file]], its own [[execution-unit|execution units]], its own L1 [[cache]] and usually an L2 cache.\n\nA processor holds several cores, each running its own program or [[thread]] at the same time: 4 to 24 in a PC, about 8 in a phone, over a hundred in a server. Many processors mix fast cores with smaller, slower ones that use less power - Arm's big.LITTLE, Intel's P- and E-cores. All run the same instructions.\n\nProcessor and chip are not the same. A [[chip]] is a piece of silicon with circuits on it; RAM and USB controllers are chips too. A typical laptop processor is one chip, but AMD's Ryzen and EPYC put the cores on several chips (chiplets) in one package, beside a chip for memory and I/O. A phone's chip, or Apple's M chips, is the other way round: one chip (a system on a chip) holds the processor and also a graphics processor, video units and more. And Windows and Linux count each thread as a logical processor, so 8 cores with SMT show as 16 processors.",
        mono: false,
    },
    Term {
        key: "register-set",
        title: "Register set - every register an instruction set defines",
        body: "Every register an instruction set defines - the instruction set being the processor family's list of instructions and how they are coded, which every processor of that family follows. The set is the same on all of them, from a cheap laptop to a server, so a program written for it runs on each.\n\nx86-64 has 16 [[general-registers|general registers]] of 64 bits (`rax` … `r15`), the instruction pointer `rip`, the flags in `rflags`, 16 vector registers `xmm0` … `xmm15` (32, and wider, with AVX-512) and the old x87 floating-point stack. AArch64 has 31 general registers `x0` … `x30`, the stack pointer `sp`, the zero register `xzr`, the flags `nzcv` and 32 vector registers `v0` … `v31`. Both also have [[special-registers|system registers]] that only the operating system may use.\n\nA set grows over the years, but only by additions, so old programs keep running: the 8086 of 1978 had 8 registers of 16 bits, x86-64 doubled them to 16 of 64 bits, and Intel's APX adds 16 more. An addition such as AVX-512 is not on every processor of the family; a program checks first (`cpuid` on x86-64, `/proc/cpuinfo` on Linux shows it). The Registers page has the set of each family.\n\nReading what the registers hold is done with a [[debugger]]: it stops the program and shows the whole set as it was at that moment. In [[gdb]] on Linux: `break _start`, `run`, `stepi` for one instruction, then `info registers` (the general registers, `rip`, `rflags`) or `info all-registers` (the whole set, the vector and x87 registers too); `p/x $rax` shows one in hexadecimal, `p $xmm0` a vector register in all its readings, `layout regs` keeps them on screen while you step. `gdb -p` and a process number attaches to a running program, `gdb ./prog core` shows a crashed one's registers at the moment of the crash, and an Arm program runs under `qemu-aarch64 -g 1234` for `target remote :1234` in `gdb-multiarch`. On Windows: Debug, Windows, Registers in Visual Studio, the right-hand panel of x64dbg, or `r` in WinDbg.\n\nA program can also show its own registers: store one in memory and print it with the system call write - after turning the number into digits, since a register holds a number, not text (lesson 8 of each course, Printing a number). Neither way reaches the [[physical-register|physical registers]], or which one stands behind a name: both show only the architectural set.",
        mono: false,
    },
    Term {
        key: "register-part",
        title: "Register parts - names for pieces of one register",
        body: "A register is one row of bits, but an instruction set may name pieces of that row too, so an instruction can work on a smaller number. They are not extra registers: writing a part changes the whole register.\n\nx86-64: `rax` is 64 bits, `eax` its lower 32, `ax` the lower 16, `al` the lowest 8 and `ah` the 8 above that (`ah` exists only for `rax`, `rbx`, `rcx`, `rdx`); `r8` has `r8d`, `r8w`, `r8b`. AArch64: `w0` is the lower 32 bits of `x0`. RISC-V has no part names: instructions such as `addw` work on the lower 32 bits and fill the register. Vector registers nest the same way: `xmm0` is the lower 128 bits of `ymm0`, which is the lower 256 of `zmm0`; on Arm `b0`, `h0`, `s0`, `d0`, `q0` are 8 to 128 bits of `v0`.\n\nWhat happens to the rest differs, and it is a classic trap. On x86-64 writing a 32-bit part clears the upper 32 bits (`mov eax, 1` leaves `rax` = 1), but writing an 8- or 16-bit part leaves the rest as it was (`mov al, 1` changes only the lowest byte). On AArch64 writing `w0` clears the upper half of `x0`. The page Hierarchy, under More registers than names, shows it in bit diagrams.",
        mono: false,
    },
    Term {
        key: "register-job",
        title: "A register's job - who decides what it is for",
        body: "What a register is used for. A job comes from one of three places, or from none.\n\nFrom the hardware: some instructions use a register without naming it, so that register is tied to them. On x86-64 `rip` always holds the next instruction's address, `push`, `pop`, `call` and `ret` move `rsp`, comparisons set `rflags`, `div` uses `rdx:rax`, a shift count goes in `cl`. On AArch64 `bl` puts the return address in `x30` and `ret` jumps there; `sp` is the stack pointer and `xzr` always reads 0. These are the [[special-registers|special registers]], or general ones with a special use.\n\nBy agreement: the calling convention, which every compiler and library on a system follows so their functions can call each other. On Linux x86-64 the first arguments go in `rdi`, `rsi`, `rdx`, `rcx`, `r8`, `r9`, the result comes back in `rax`, and `rbx`, `rbp`, `r12` … `r15` must be kept unchanged by a function; Windows uses `rcx`, `rdx`, `r8`, `r9` instead. On AArch64 `x0` … `x7` take the arguments, `x0` the result, and `x19` … `x28` must be kept. System calls have their own agreement: the number in `rax` or `x8`. The processor does not enforce any of this; break it and only the function you call goes wrong.\n\nEverything else is yours: in your own code you choose which register holds what. The old x86 names still tell the jobs of the 8086: `ax` the accumulator, `cx` the counter, `si` and `di` source and destination index.",
        mono: false,
    },
    Term {
        key: "register-name",
        title: "Register names - the registers a program sees",
        body: "How an instruction says which register it means: `rax`, `x0`, `a7`. In the machine code a name is only a number in a few bits of the instruction - 4 bits pick one of 16 on x86-64, 5 bits one of 32 on AArch64 and RISC-V.\n\nThe names are the architectural registers: [[register-set|the set]] the instruction set defines, the same on every processor of that family, and the only registers a program can see. A fast [[core]] has many more [[physical-register|physical registers]] and keeps changing which one stands behind a name (register renaming); the program never notices, since a value written to `rax` is read back from `rax`.\n\nOne register can have several names, one per [[register-part|part]]: on x86-64 `eax` is the lower 32 bits of `rax`, `ax` the lower 16, `al` the lower 8; on Arm `w0` is the lower 32 bits of `x0`. And some names are not ordinary registers: `xzr` on Arm and `zero` on RISC-V always read 0.",
        mono: false,
    },
    Term {
        key: "spilling",
        title: "Spilling - moving a register to memory for lack of registers",
        body: "Putting a register's value in memory because there are not enough registers for everything needed at once, and loading it back later. The memory is a slot on the stack. On x86-64 a spill and its reload look like `mov [rsp + 8], rbx` ... `mov rbx, [rsp + 8]`; on Arm `str x19, [sp, #8]` ... `ldr x19, [sp, #8]`. In between, the register is free for something else.\n\nA compiler spills when more values are alive at the same moment than the instruction set has names - after it has mapped its [[virtual-register|virtual registers]] onto them. Each spill costs a store and a load. The value is almost always still in the L1 [[cache]], so that is a few cycles, not a trip to RAM, but in a tight loop it adds up. x86-64, with 16 general registers, spills more often than AArch64 or RISC-V with 31 or 32; Intel's APX extension adds 16 more for that reason.\n\nIn assembly you spill yourself: when you run out of registers, you store one on the stack (`push`, or a store to a slot below the stack pointer) and load it back when you need it. Lesson 7 of each course, The stack and functions, shows the stack.",
        mono: false,
    },
    Term {
        key: "linear-scan",
        title: "Linear scan - register allocation in one pass",
        body: "A fast way of doing [[register-allocation|register allocation]], in one walk through the code (Poletto and Sarkar, 1999). Every value has a live interval: from the instruction that computes it to the last that uses it. The intervals are sorted by where they start, then taken in that order. At the start of each one, values whose interval has already ended give their register back; the new value takes a free register. If none is free, the value whose interval ends furthest away is [[spilling|spilled]] - it would hold a register longest.\n\nWith two registers: `a` lives from instruction 1 to 4, `b` from 2 to 6, `c` from 5 to 8. `a` gets r1, `b` gets r2; at 5, `a` has ended, so `c` takes r1. Nothing is spilled.\n\nIt looks at each value once instead of comparing every pair, as colouring does, so it is much faster and a little worse: now and then it spills where colouring would not have. That trade suits a [[jit|JIT compiler]], which compiles while the program waits - the HotSpot client compiler in Java uses it. Compilers that build a program in advance, such as [[gcc|GCC]] and [[clang]], take the time for the better methods.",
        mono: false,
    },
    Term {
        key: "register-allocation",
        title: "Register allocation - choosing which register holds what",
        body: "The compiler step that decides which register holds which value. For every value it works out where it is alive: from the instruction that computes it to the last one that uses it. Two values alive at the same moment need different registers; two that never overlap can share one.\n\nThe classic method treats it as colouring a map: every value is a dot, a line joins two values alive at the same time, and the dots must be coloured so no line joins two of the same colour, with one colour per register - 16 on x86-64. When that cannot be done, one value is [[spilling|spilled]] to the stack and the colouring tried again. [[jit|JIT compilers]], which must be fast, use a quicker method that walks through the code once ([[linear-scan|linear scan]]).\n\nSome registers are fixed for it: the calling convention puts arguments in `rdi`, `rsi` (Linux x86-64) or `x0`, `x1` (Arm) and the result in `rax` or `x0`, a call may overwrite the caller-saved registers, and a few x86-64 instructions insist on their own (`div` uses `rdx:rax`, a shift count goes in `cl`). With [[gcc|GCC]] at `-O0` there is hardly any allocation: every variable lives on the stack and is loaded for each use; `-O2` keeps them in registers. In assembly you are the register allocator.",
        mono: false,
    },
    Term {
        key: "variable",
        title: "Variable - a named value in a program",
        body: "In Python, C or Rust you give values names, as many as you like: `total = a + b`. A variable says what a value means, not where it is: the compiler decides that, and the place can change while the program runs.\n\nMost short-lived variables spend their whole life in a register and never touch memory - after [[register-allocation|register allocation]] they are a name such as `rax`. A variable goes to memory when its address is taken (`&x` in C), when it is too big for a register (an array, a struct), when there are too few registers ([[spilling]]), or when it must outlive a function: locals go on the stack, globals in the data section. One variable can be in a register in one part of a function and on the stack in another.\n\nC's `register` keyword once asked for a register; compilers ignore it now, and C++17 removed it. `volatile` does the opposite: every use reads memory. In Python and JavaScript a variable is an object in memory; the registers hold the interpreter's own work. Assembly has no variables of this kind: you choose a register, or a [[label]] for a place in memory, yourself.",
        mono: false,
    },
    Term {
        key: "context-switch",
        title: "Context switch - one thread's registers out, another's in",
        body: "A [[core]] runs one [[thread]] at a time, but a system has hundreds. Many times a second - on a timer [[interrupt]], or when a thread waits for a disk or the network - the [[kernel]] stops the running thread, stores all its [[register|registers]] in [[memory]], and loads another thread's: [[general-registers|general registers]], flags ([[rflags]] on x86-64, [[pstate|NZCV]] on AArch64), [[special-registers|stack pointer]], [[special-registers|instruction pointer]], and the [[vector-registers|floating-point and vector registers]]. If the next thread belongs to another process, the kernel also switches the [[page-table|page table]], and with it the [[address-space|address space]]. Then it returns to [[user-mode|user mode]]. When the first thread's turn comes again, its registers are loaded back, and to it nothing has happened.\n\nThe [[vector-registers|vector registers]] make it expensive: with AVX-512, x86-64 has 32 of 64 bytes each ([[zmm]]) plus [[x86-k|mask registers]], over 2 KiB per thread, saved with special instructions (`xsave`, `xrstor`). A switch takes a few microseconds, most of it the [[cache|caches]] and the [[tlb|TLB]] refilling. Linux and Windows both work this way; on Windows `GetThreadContext` reads a stopped thread's saved registers, on Linux a [[debugger]] such as [[gdb]] reads them with `ptrace`. To count them: `vmstat 1` on Linux (column cs, a few thousand per second per core is normal), Performance Monitor's Context Switches/sec on Windows.\n\nA [[system-call|system call]] also goes through registers: the call number and arguments go in ([[rax]], [[rdi]], [[rsi]], … on x86-64 Linux; [[x8]], [[x0]], [[x1]], … on Arm), the result comes back in [[rax]] or [[x0]]. The x86-64 [[syscall-instr|syscall]] instruction overwrites [[rcx]] and [[r8-r15|r11]] itself, so a program must not keep anything there across it. Before a [[signal]] handler runs, the kernel saves the thread's registers on its [[stack]] and restores them afterwards.",
        mono: false,
    },
    Term {
        key: "debugger",
        title: "Debugger - looking at registers while a program runs",
        body: "A debugger stops a program - at a breakpoint, after one instruction, or when it crashes - and shows its registers as the program left them. It can change them too, and let the program go on.\n\nOn Linux that is [[gdb]] (package `gdb` on every distribution) or lldb. In gdb, `info registers` shows the general registers, `p/x $rax` one in hexadecimal, `set $rax = 5` changes it, `stepi` runs one instruction, and `layout regs` keeps the registers on screen while you step. An Arm program under [[qemu]]: start it with `qemu-aarch64 -g 1234 prog`, then in a [[gdb]] that knows Arm (`gdb-multiarch` on Debian and Ubuntu) type `target remote :1234`. On Windows: the Registers window of Visual Studio, WinDbg, or x64dbg.\n\nThe debugger asks the operating system: on Linux through `ptrace`, which reads the registers the kernel saved when it stopped the thread (a [[context-switch|context switch]]). It shows the [[register-name|architectural registers]] only - the [[physical-register|physical]] ones stay invisible. A core dump, written when a program crashes, holds the registers of that moment, so a debugger can show them afterwards.",
        mono: false,
    },
    Term {
        key: "gdb",
        title: "gdb - the GNU debugger",
        body: "The GNU debugger, from 1986: it runs a program under its control, stops it where you ask, and shows and changes its registers and memory. It handles C, C++, Rust, Go and plain assembly, and is the usual debugger on Linux.\n\nFor assembly: `set disassembly-flavor intel` for Intel syntax, `break _start` and `run`, then `stepi` runs one instruction (`nexti` steps over a `call`), `info registers` shows the registers, `x/8xb $rsp` eight bytes of memory at the stack pointer in hexadecimal, `disassemble` the instructions around where it stopped, `bt` the chain of calls. `layout asm` and `layout regs` split the terminal to show the code and the registers as you step. Assembling with `as -g` lets it show your source lines too.\n\nThe package is `gdb` on NixOS, Debian, Ubuntu, Fedora, Arch and openSUSE. For a program of another processor, such as Arm under [[qemu]], Debian and Ubuntu have `gdb-multiarch`. On Windows, MSYS2 has a gdb for Windows programs; macOS uses lldb, LLVM's debugger, whose commands differ but do the same.",
        mono: true,
    },
    Term {
        key: "jit",
        title: "JIT compiler - compiling while the program runs",
        body: "Just-in-time: the program is turned into machine code while it runs, not beforehand. A compiler such as [[gcc|GCC]], [[clang]] or rustc works ahead of time: it makes the whole program first, and then it is run. A JIT starts by interpreting the program, counts which functions run often, and compiles only those - and may compile them again with more optimisation, using what it has seen, such as which types really occur.\n\nJava's HotSpot, .NET for C#, and the JavaScript engines of every browser - V8 in Chrome and Node.js, SpiderMonkey in Firefox, JavaScriptCore in Safari - work this way, and so does PyPy for Python.\n\nBecause the program waits while it compiles, compile time counts: a JIT uses quick methods, such as [[linear-scan|linear scan]] for [[register-allocation|register allocation]]. And it writes machine code into memory and then runs it, which needs memory that is first writable and then executable - something some systems allow only to trusted programs.",
        mono: false,
    },
    Term {
        key: "clang",
        title: "clang - the LLVM compiler for C and C++",
        body: "A compiler for C, C++ and Objective-C, the best-known part of the LLVM project, begun at Apple in 2007. It is the standard compiler on macOS (it comes with Xcode), on FreeBSD and for Android, and is available on every Linux; Visual Studio installs it on Windows too (`clang-cl`). Like [[gcc|GCC]], it compiles ahead of time.\n\nclang is the front end: it reads the C and writes LLVM IR, a program for a machine with unlimited [[virtual-register|virtual registers]] (`%t1 = add i64 %a, %b`). LLVM, the back end, optimises that and does the [[register-allocation|register allocation]] and the machine code - the same back end that Rust, Swift and Zig use. That is why one clang can build for any processor LLVM knows: `clang --target=aarch64-linux-gnu` makes Arm code on a PC, given an Arm linker and libraries.\n\nIts options follow GCC's: `clang -S prog.c` leaves the assembly, `-masm=intel` writes it in Intel syntax, `-O0` to `-O3` as with GCC. It assembles with its own built-in assembler instead of calling GNU [[as]], and links with [[ld]] or LLVM's own `lld`. The package is `clang` on NixOS, Debian, Ubuntu, Fedora, Arch and openSUSE.",
        mono: true,
    },
    Term {
        key: "gcc",
        title: "GCC - the GNU Compiler Collection",
        body: "The GNU project's compiler for C, C++, Fortran, Ada, Go, D and more, begun in 1987. It is the usual compiler on Linux and builds the Linux kernel itself. It works ahead of time: the whole program is compiled before it runs (unlike a [[jit|JIT]]).\n\n`gcc prog.c -o prog` runs three steps: the compiler proper writes assembly, then it calls [[as]] and [[ld]] - the same GNU tools the courses use. `gcc -S prog.c` stops after the first step and leaves `prog.s`, the assembly it wrote (AT&T syntax; `-masm=intel` for Intel), a good way to see [[register-allocation|register allocation]] at work: compare `-O0` with `-O2`. Inside, it works with pseudo-registers, its [[virtual-register|virtual registers]], until its register allocator maps them onto the real names.\n\nThe package is `gcc` on NixOS, Debian and Ubuntu (`build-essential` brings it with make), Fedora, Arch and openSUSE. On Windows, MinGW-w64, through MSYS2, is GCC making Windows programs. Its main rival is [[clang]], built on LLVM.",
        mono: false,
    },
    Term {
        key: "virtual-register",
        title: "Virtual registers - a compiler's unlimited registers",
        body: "Registers that exist only inside a compiler, while it turns a program into machine code. It first writes the program in an in-between form with as many registers as it likes, a new one for every value: in LLVM, the compiler behind [[clang]] and Rust, `%t1 = add i64 %a, %b`; [[gcc|GCC]] calls them pseudo-registers. Each such value is written only once, which makes it easy for the compiler to see what depends on what.\n\nThen [[register-allocation|register allocation]] maps them onto the [[register-name|architectural registers]], the 16 or 32 names of the instruction set. Two values that are never needed at the same time can share one name. When more values are alive at once than there are names, some go to memory on the stack and are loaded back when needed: [[spilling]]. Compilers that run while a program runs (the [[jit|JIT]] in Java or a JavaScript engine) do the same.\n\nThe processor never sees a virtual register: by then every one is a name such as `rax`, or a place on the stack. In assembly you do this step yourself, choosing which register holds what.",
        mono: false,
    },
    Term {
        key: "physical-register",
        title: "Physical registers - the registers that really exist",
        body: "The registers that really exist: the rows of bit cells in a core's [[register-file|register file]]. The registers a program names - `rax`, `x0` - are architectural registers, names the instruction set defines; a physical register is the storage that stands behind a name at a given moment.\n\nA simple in-order core has one physical register per name, fixed. A fast core has far more: about 200 to 400 integer ones and as many for floating point and vectors in current Intel, AMD and Apple cores, behind 16 or 32 names. A table in the core, the rename table, says which physical register each name stands for. When an instruction writes `rax`, the core takes a free physical register for the result and points `rax` at it; the old one is freed once no instruction still needs its value. Two instructions that only reuse a name then get different physical registers and need not wait for each other.\n\nNo instruction can name a physical register, and a program cannot tell how many there are: it sees only the names. When the core guessed a branch wrong, it throws away the work since then and sets the table back, so the names hold what they would have held.\n\nPhysical, architectural and virtual are not three kinds of register side by side but three levels, each mapped onto the next. [[virtual-register|Virtual registers]] exist only inside a compiler while it works, as many as it likes; the compiler assigns them to the architectural registers, the 16 or 32 names of the instruction set, and puts what does not fit on the stack ([[spilling]]). The core then maps each name onto a physical register at run time. C's `a + b` may become the compiler's virtual register `%t1`, then `rax` in the program, then physical register 137 in the core. Only the physical registers hold anything; the other two are names. In assembly you work at the middle level only: you write the names yourself, so there are no virtual registers, and the physical ones you cannot see.",
        mono: false,
    },
    Term {
        key: "register-file",
        title: "Register file - where the registers are",
        body: "The block of circuits inside a [[core]] that holds its registers: each register a row of bit cells, with wires (ports) to read and write them. It sits right next to the [[execution-unit|execution units]], so a value goes from a register into an adder and back within one clock cycle.\n\nIt has no addresses, as [[memory]] has: an instruction picks a register by its number, coded in a few bits of the instruction. A fast core holds more [[physical-register|physical registers]] than the names a program sees, and hands the names out as it goes (the page More registers than names).\n\nThe name has nothing to do with a file on disk. \"File\" is used in its older sense of a row of things kept in order, as in a card file: the registers stand side by side in an array, each picked by its number.",
        mono: false,
    },
    Term {
        key: "execution-unit",
        title: "Execution units - the parts of a core that do the work",
        body: "The circuits in a [[core]] that carry out what an instruction asks: integer units ([[alu|ALUs]]) that add, subtract, compare and do [[bitwise-logic|bitwise logic]], a [[multiplier]] and a divider, [[fp-vector-unit|floating-point and vector units]], load and store units that reach [[memory]], and a [[branch-unit|branch unit]] that decides on [[jump|jumps]].\n\nA current core has several of each kind - four to six integer [[alu|ALUs]] - so it can run several instructions in the same clock cycle, as long as they do not need each other's results. They read their numbers from the [[register-file|register file]] and write the result back there.",
        mono: false,
    },
    Term {
        key: "alu",
        title: "ALU - the arithmetic logic unit",
        body: "The integer workhorse of a [[core]]: one circuit that takes two whole numbers from registers and adds, subtracts, compares, does [[bitwise-logic|bitwise logic]] or shifts, in one clock cycle. It holds an [[adder]], which does subtraction and comparison too ([[comparator]]), logic gates for `and`, `or`, `xor`, and a [[shifter]]. The instruction says which of these to use; the result goes back to a register, and on x86-64 and Arm the flags (zero, negative, carry, overflow) are set for a later instruction to test.\n\nMost instructions in a program are ALU work: `add rax, rbx`, `sub x0, x1, x2`, `and`, `cmp`, `lsl`. That is why a current core has four to six of them, Intel's and AMD's as well as Arm's and Apple's, and runs that many such instructions per cycle when they do not wait for each other. Multiplication and division usually have units of their own ([[multiplier]]).",
        mono: false,
    },
    Term {
        key: "shifter",
        title: "Shifter - moving the bits of a number left or right",
        body: "The part of an [[alu|ALU]] that moves all the bits of a number a number of places to the left or right. Shifting left by 1 doubles a number, by 3 multiplies it by 8; shifting right divides by a power of two, dropping the remainder. A logical shift right fills the top with zeros (for unsigned numbers); an arithmetic one copies the sign bit, so negative numbers stay negative. A rotate puts the bits that fall out at one end back in at the other.\n\nIn assembly: `shl`, `shr`, `sar`, `rol`, `ror` on x86-64; `lsl`, `lsr`, `asr`, `ror` on AArch64; `sll`, `srl`, `sra` on RISC-V. The circuit is a barrel shifter, which moves by any distance from 0 to 63 in one cycle, not one place at a time. Arm can even shift an operand on the way into another instruction: `add x0, x1, x2, lsl #3` adds `x2` times 8. Compilers use shifts for multiplying and dividing by powers of two, and with [[bitwise-logic|bitwise logic]] to pick fields out of a number.",
        mono: false,
    },
    Term {
        key: "bitwise-logic",
        title: "Bitwise logic - and, or, xor, not on every bit",
        body: "Operations that treat a number as a row of separate bits and work on each position on its own, with no carry between them. `and` gives 1 where both bits are 1, `or` where at least one is, `xor` where they differ, `not` flips every bit. In assembly: `and rax, rbx`, `or`, `xor`, `not` on x86-64; `and x0, x1, x2`, `orr`, `eor`, `mvn` on AArch64; `and`, `or`, `xor` on RISC-V.\n\nWhat they are used for: `and` with a mask keeps some bits and clears the rest (`and eax, 0xff` keeps the lowest byte), `or` sets bits, `xor` flips them, and `xor eax, eax` is the usual way to set a register to 0. Shifts (`shl`, `lsl`) move the bits left or right and belong to the same family. Each takes one cycle in an [[alu|ALU]].",
        mono: false,
    },
    Term {
        key: "fp-vector-unit",
        title: "Floating-point and vector units - fractions and many numbers at once",
        body: "Execution units for the numbers an [[alu|ALU]] does not handle. A floating-point unit computes with fractions and very large or small numbers (`float`, `double`): add, multiply, divide, square root, often a multiply and add in one step (fused multiply-add). A vector unit does the same operation on several numbers side by side - four 32-bit numbers in a 128-bit register, sixteen in a 512-bit one - which is what makes video, audio, graphics and machine learning fast.\n\nOn current cores the two are one: floating point is done in the [[vector-registers|vector registers]] too, with SSE and AVX on x86-64 (`addsd xmm0, xmm1`, `vaddps ymm0, ymm1, ymm2`), NEON and SVE on AArch64 (`fadd d0, d1, d2`, `fadd v0.4s, v1.4s, v2.4s`), and the F, D and V extensions on RISC-V. A floating-point add takes about 3-4 cycles, but a new one can start every cycle, and a core has two to four such units.",
        mono: false,
    },
    Term {
        key: "branch-unit",
        title: "Branch unit - deciding whether a jump is taken",
        body: "The execution unit that carries out [[jump|jumps]]. For a conditional jump it checks the condition - on x86-64 and Arm by reading the flags a `cmp` left, on RISC-V by comparing two registers itself ([[comparator]]) - and works out the target address. If the jump is taken, the core continues there instead of with the next instruction.\n\nThe core does not wait for it. Long before the branch unit has the answer, a branch predictor at the front of the core has guessed it, and instructions along the guessed path are already running ([[speculative-execution|speculative execution]]). The branch unit's real job is checking that guess: if it was wrong, everything after the jump is thrown away and the core starts again at the right place, costing some 15-20 cycles. Current cores have one or two branch units.",
        mono: false,
    },
    Term {
        key: "jump",
        title: "Jump - continuing somewhere else in the program",
        body: "An instruction that changes where the processor reads its next instruction: instead of the one that follows, it continues at a [[label]]. Assembly has no `if`, `while` or `for`; every one of them is built from jumps. An unconditional jump always goes (`jmp loop` on x86-64, `b loop` on AArch64, `j loop` on RISC-V); a conditional one only when a condition holds (`jl`, `jne` after a `cmp` on x86-64; `b.lt`, `cbz` on AArch64; `blt a0, a1, done` on RISC-V). Also called branches - Arm and RISC-V say branch, Intel says jump.\n\nA call (`call`, `bl`, `jal`) is a jump that also keeps the address to come back to, and a return (`ret`) jumps back there. An indirect jump takes its target from a register (`jmp rax`, `br x0`), as switch tables and function pointers need. The [[branch-unit|branch unit]] carries them out.",
        mono: false,
    },
    Term {
        key: "memory",
        title: "Memory - RAM, where programs and data live",
        body: "Main memory, or RAM: gigabytes on memory modules outside the processor chip (in phones and Apple's Macs, in the same package). Every byte has an address, a number, and a program reaches it by that number. The program's code and data are there, and so is its stack.\n\nIt is far away for the core: reading takes about 80-100 ns, several hundred clock cycles. That is why the [[cache|caches]] keep copies close by, and why work happens in registers: a value is loaded from memory into a register, worked on there, and stored back.",
        mono: false,
    },
    Term {
        key: "cache-lookup",
        title: "How a read finds its copy - a cache lookup, step by step",
        body: "A program only ever gives an address. `mov rax, [rbx]` on x86-64, `ldr x0, [x1]` on AArch64, `ld a0, 0(a1)` on RISC-V: each says read 8 bytes at this address, and nothing about where they are. Finding them is the hardware's job, in these steps.\n\n1. Translate. The address is virtual. The [[tlb|TLB]] turns it into a physical one ([[paging]]); say `0x404128` becomes `0x1a2b3128`. The lowest 12 bits, the place within the 4 KiB page, stay the same - so the L1 cache can start its lookup with them while the translation is still under way.\n\n2. Split the address. A cache does not hold single bytes but lines of 64 bytes (128 on Apple's M chips), each a copy of 64 bytes of RAM starting at a multiple of 64. The cache cuts the address in three: the lowest 6 bits say which byte within the line (`0x28`, byte 40); the next bits say which set to look in; the rest, the tag, say which of all the lines that could go there this one is. A typical L1 for data - 48 KiB on recent Intel cores, 32 KiB on AMD's - has 64 sets, so bits 6-11 pick the set: 4 here. The tag is `0x1a2b3`.\n\n3. Look in L1. Each set has room for a few lines, its ways: 12 on that Intel L1, 8 on AMD's. The cache reads all the tags of set 4 at once and compares them with `0x1a2b3`. If one matches - a hit, which is what happens for most reads - the 8 bytes from byte 40 of that line go to the register, about 4-5 cycles after the instruction asked.\n\n4. On a miss, go further. L2 is asked the same question, with more sets and ways; then L3, shared by the cores; then the memory controller fetches the line from RAM. Each level that did not have it keeps a copy on the way back, so the next read nearby hits in L1. To make room, a set throws out a line it has not used for a while; if that line was changed, it is written back to the next level first.\n\n5. Writes. A [[store]] goes to the line in L1 too - fetched first if it is not there - and marks it changed. RAM gets the new bytes only when the line is thrown out (write-back), so many stores to the same line cost one write to RAM.\n\n6. Other cores. Several cores may hold copies of one line. A protocol between the caches (MESI and its variants) keeps them consistent: before a core writes, the other copies are invalidated, and a core reading a line another core has changed gets it from that core's cache. This is the cost two threads pay for writing the same line, even different bytes of it (false sharing).\n\n7. Guessing ahead. Prefetchers in each cache watch the addresses: reading line after line in order, or every 256th byte, makes them fetch the next lines before they are asked for. That is why walking through an array is fast and following a linked list scattered through memory is slow.\n\nFetching instructions works the same way, with the L1 instruction cache. What a program can do is arrange its data so that what it uses together lies together, and give hints: prefetch instructions (`prefetcht0` on x86, `prfm` on AArch64, `dcbt` on PowerPC) and stores that bypass the cache (`movnti` on x86). Instructions that empty or flush a cache line (`clflush`, AArch64's `dc civac`) are mostly for the kernel and device drivers.\n\nTo see your own processor's caches: on Linux `lscpu` (sizes) and the files under `/sys/devices/system/cpu/cpu0/cache/` (line size, sets, ways per level); on Windows the CPU page of Task Manager (sizes) and Sysinternals' `coreinfo -l`.",
        mono: false,
    },
    Term {
        key: "cache",
        title: "Cache - copies of memory close to the core",
        body: "Small, fast memory on the processor chip that keeps copies of the parts of [[memory]] used recently. L1, the smallest and nearest, belongs to one [[core]] (about 32-64 KiB for data, as much for instructions); L2 is larger and usually per core too; L3 is tens of MiB, shared by all cores.\n\nA program never names a cache: [[cache-lookup|it reads an address]], and the hardware looks in L1, then L2, then L3, then RAM, and keeps a copy of the 64 bytes around it on the way. The nearer the copy, the sooner the value arrives - the page Near and far gives the times.",
        mono: false,
    },
    Term {
        key: "adder",
        title: "Adder - the circuit that adds",
        body: "A circuit that adds two binary numbers, bit by bit with a carry, the way addition on paper works. A 64-bit adder finishes within one clock cycle. It also notes the carry out of the top bit and whether the result overflowed, in flags a later instruction can test.\n\nSubtraction uses the same adder: `a - b` is `a` plus `b` with its bits flipped, plus 1 (two's complement). So `add` and `sub`, `add rax, rbx` and `sub x0, x1, x2`, run on the same circuit in an integer ALU, one of the core's [[execution-unit|execution units]].",
        mono: false,
    },
    Term {
        key: "multiplier",
        title: "Multiplier - the circuit that multiplies",
        body: "A circuit that multiplies two binary numbers: many additions of shifted copies, done side by side in a tree of adders. It is much larger than an [[adder]], and a 64-bit multiplication takes about 3 clock cycles on current x86-64 and Arm cores. It is pipelined, though: a new multiplication can start every cycle while earlier ones are still going.\n\nDivision has a unit of its own and is slower still, often 10 to 40 cycles, and not pipelined - which is why compilers turn a division by a constant into a multiplication.",
        mono: false,
    },
    Term {
        key: "comparator",
        title: "Comparator - deciding which number is larger",
        body: "Comparing two numbers is a subtraction whose result is thrown away: only the flags are kept - zero if they are equal, negative, carry, overflow. `cmp rax, rbx` (x86-64) and `cmp x0, x1` (Arm) do exactly that, on the [[adder]] of an integer ALU, and a conditional jump after them reads the flags: `jl`, `b.lt`.\n\nRISC-V and MIPS have no flags: the branch compares itself, as in `beq a0, a1, done` or `blt a0, a1, done`, with a comparator in the branch unit.",
        mono: false,
    },
    Term {
        key: "thread",
        title: "Thread - one stream of instructions",
        body: "A sequence of instructions running one after another, with its own registers and its own stack. A program starts as one thread and may start more, which run at the same time on different [[core|cores]] and share the program's memory.\n\nThe operating system shares the cores between all threads: many times a second it stops one, saves its registers to memory, loads another's and lets that run. To a thread nothing seems to happen - its registers are back as it left them.",
        mono: false,
    },
    Term {
        key: "coarse-mt",
        title: "Coarse-grained multithreading - switch when a thread waits",
        body: "A core holds the registers of two or more [[thread|threads]] but runs one at a time. It keeps running that thread until it stalls on something slow - mostly a [[cache]] miss that has to go all the way to [[memory]], a few hundred clock cycles - and then switches to another thread, which runs while the first one's data arrives. Also called block or switch-on-event multithreading.\n\nWhat coarse means here: rough, in big pieces, as coarse sand has big grains and fine sand small ones (Dutch: grof and fijn). The grain is how long one thread keeps running before the core switches: here many cycles, often hundreds, until it waits for memory; in [[fine-mt|fine-grained]] multithreading the smallest piece possible, one cycle. Computing uses the same pair elsewhere: coarse-grained locking puts one lock on a whole table, fine-grained locking one on each row.\n\nThe switch is not free: the instructions already in the core's pipeline for the stalled thread are thrown away, so it costs some cycles. That is why only long waits trigger it; short stalls of a few cycles are not covered, and in every cycle only one thread works.\n\nWhere it was used: IBM's RS64 processors for its AS/400 servers (late 1990s) and Intel's Itanium 2 \"Montecito\" (2006), which switched between two threads on a miss in its last cache. Today's large cores use [[smt|simultaneous multithreading]] instead. To the operating system - Linux, Windows or any other - each thread looks like a processor of its own, just as with SMT.",
        mono: false,
    },
    Term {
        key: "fine-mt",
        title: "Fine-grained multithreading - a different thread every cycle",
        body: "A core holds the registers of several [[thread|threads]] and takes an instruction from the next one every clock cycle, in turn, whether the current one waits or not. Also called interleaved or barrel multithreading - the threads come round like the chambers of a revolver's barrel.\n\nThe gain: by the time a thread's turn comes again, its previous instruction has finished, so the core needs no logic to detect dependencies between instructions or to hide short waits; with enough threads even [[memory]] waits disappear. The cost: one thread alone runs at a fraction of the core's speed, and in every cycle still only one thread works.\n\nWhere it was used: the peripheral processors of the CDC 6600 (1964), the Tera MTA (128 threads per processor), and Sun's UltraSPARC T1 \"Niagara\" (2005): 8 simple cores of 4 threads each, which Solaris or Linux saw as 32 processors - built for servers with many small requests. GPUs work in a similar way, switching between groups of threads to hide memory waits. Large PC and server cores use [[smt|simultaneous multithreading]] instead.",
        mono: false,
    },
    Term {
        key: "smt-name",
        title: "Simultaneous multithreading - the name, where it comes from, and how to see it",
        body: "The name says what it does: multithreading, one core holding several [[thread|threads]]; simultaneous, their instructions running in the same clock cycle rather than taking turns. SMT is the short form, Hyper-Threading Intel's brand name for the same thing, and a thread on it is often called a logical processor or a hardware thread.\n\nWhere it comes from: Dean Tullsen, Susan Eggers and Henry Levy at the University of Washington named and described it in 1995. DEC planned it for the Alpha 21464, which was cancelled; Intel's Pentium 4 brought it to PCs in 2002, IBM's POWER5 to servers in 2004, and AMD's cores have had it since Zen in 2017.\n\nHow to see it: on Linux - every distribution, NixOS included - `lscpu` shows Thread(s) per core: 2 with SMT, 1 without, and `cat /sys/devices/system/cpu/smt/active` prints 1 or 0. On Windows Task Manager's Performance tab shows Cores and Logical processors, as does `Get-CimInstance Win32_Processor | Select NumberOfCores, NumberOfLogicalProcessors` in PowerShell.\n\nHow to turn it off: in the firmware setup (BIOS/UEFI), on every system; on Linux also with the boot option `nosmt`, or while running with `echo off | sudo tee /sys/devices/system/cpu/smt/control`; on NixOS `boot.kernelParams = [ \"nosmt\" ];` in the configuration. Some do so for security: two threads on one core share its caches, and attacks such as [[l1tf|L1TF]] and [[mds|MDS]] (2018-2019) let one thread read the other's data through them. OpenBSD turns SMT off by default for that reason.",
        mono: false,
    },
    Term {
        key: "smt",
        title: "SMT and Hyper-Threading - two threads on one core",
        body: "[[smt-name|Simultaneous multithreading (SMT)]] lets one [[core]] run two [[thread|threads]] at once; {{Hyper-Threading is Intel's name for it}}, and AMD's cores have it too. Each thread has its own set of registers - its own `rax`, its own instruction pointer - but the two share the core's [[execution-unit|execution units]] and [[cache|caches]]. When one thread waits for memory, the other keeps the units busy.\n\nThe operating system sees each thread as a processor of its own: 8 cores show as 16. IBM's POWER cores run up to 8 threads each. Most Arm cores, Apple's among them, have no SMT, and Intel left it out of its 2024 laptop and desktop chips.\n\nMultithreading alone means less. In {{software}} it is a program with several threads; on one core the operating system makes them take turns, many times a second, which only looks simultaneous. In {{hardware}} it means a core holds several threads' registers at once and moves between them without the operating system. It can do that in {{three ways}}: [[coarse-mt|coarse-grained, running one thread until it waits for memory and then switching]] (Intel's Itanium); [[fine-mt|fine-grained]], taking the next thread every clock cycle (Sun's UltraSPARC T1); or simultaneous.\n\nSimultaneous is the difference: in one clock cycle the core takes instructions from each of the threads it holds, so its adders can work for thread A and thread B in the same cycle. In the other two kinds only one thread works per cycle. SMT pays off only on a core that can already run several instructions per cycle, the large desktop and server cores.\n\nThe three compared. [[coarse-mt|Coarse-grained]] is the simplest to build - a normal core with extra registers and a switch - and runs one thread at full speed until it stalls, putting the long waits for memory to use; but each switch throws away the pipeline's work, short stalls of a few cycles stay uncovered, and only one thread works per cycle.\n\n[[fine-mt|Fine-grained]] switches for free and lets each core be very simple, with no logic for dependencies between instructions or for short waits, and with enough threads even memory waits disappear - good for many small jobs at once, servers and GPUs; but one thread alone runs at a fraction of the speed (a quarter with 4 threads), even when nothing else runs, it needs many threads to pay off, and still only one works per cycle.\n\nSimultaneous lets several threads work in the same cycle, filling units one thread leaves idle, while a thread alone still gets the whole core; it covers short and long waits alike, for little extra - roughly 5% more chip area for typically 15-30% more work done. But it is the most complex to build, pays off only on wide cores, the threads compete for caches and units so each runs slower than alone and some workloads even lose, the shared caches leak data between them ([[l1tf|L1TF]], [[mds|MDS]] - why some turn it off), and timing becomes less predictable, which matters for real-time work.\n\nIn short: coarse-grained is cheap but leaves much idle, fine-grained wins with many simple threads and loses with one, and SMT gets the most out of a large core at the price of complexity and security. The percentages are common estimates.\n\nSwitching between the three is not possible: which one a core uses is fixed when the chip is designed, in its circuits, and no setting turns an SMT core into a fine-grained one. Today's PC and server processors have SMT or no multithreading at all; coarse- and fine-grained live only in older or special chips. What can be switched is SMT on or off - off, every core runs one thread, none of the three.\n\nIn the firmware setup (BIOS/UEFI) on every system: an option named Hyper-Threading, SMT or Logical processors. On Linux, every distribution: while running `echo off | sudo tee /sys/devices/system/cpu/smt/control` (`on` to undo), checked with `cat /sys/devices/system/cpu/smt/active`; at boot the kernel option `nosmt`, on NixOS `boot.kernelParams = [ \"nosmt\" ];`. Windows has no switch of its own, only the firmware's; Task Manager then shows as many logical processors as cores. IBM POWER is the exception in one way only: there you choose the number of threads per core, while running - `ppc64_cpu --smt=1`, `2`, `4` or `8` - but the core stays SMT; at 1 it simply runs one thread.\n\nIn between, with SMT left on: pin a program to one thread of each core so it shares no core - `taskset -c 0,2,4,6 prog` on Linux, on Windows Task Manager, Details, Set affinity; `lscpu -e` shows which numbers are threads of the same core, which differs per processor. And core scheduling (Linux 5.14 and later) lets only threads of the same trusted group share a core: the security of SMT off without losing SMT everywhere.",
        mono: false,
    },
    Term {
        key: "memory-cell",
        title: "Memory cell - where one bit is kept",
        body: "A circuit that holds one bit, 0 or 1. A 64-bit register is 64 of them in a row.\n\nRegisters and [[cache|caches]] use SRAM cells: six transistors in two loops that keep each other in place, holding the bit as long as the power is on, and read in a fraction of a nanosecond. RAM uses DRAM cells: one transistor and a tiny capacitor, far smaller, so gigabytes fit on a module - but the charge leaks away and must be refreshed every 64 ms or so, and reading is slower.\n\nA register cell is bigger than a cache cell: it gets extra transistors and wires for every [[port]].",
        mono: false,
    },
    Term {
        key: "port",
        title: "Port - a way in or out of the register file",
        body: "A set of wires that reads or writes one register per clock cycle: a register number goes in, and 64 bits come out (a read port) or go in (a write port). `add x0, x1, x2` needs two read ports and one write port. A core that runs six instructions per cycle needs about twelve read ports and six write ports.\n\nEvery port adds wires and transistors to every [[memory-cell|memory cell]], so a cell grows quickly with the number of ports, and the whole [[register-file|register file]] with ports times registers. A bigger file is slower to reach, and it has to keep up with the [[execution-unit|execution units]] every cycle. That is why a processor has 16 or 32 register names, not thousands.",
        mono: false,
    },
];

pub fn term(key: &str) -> Option<&'static Term> {
    TERMS
        .iter()
        .chain(crate::course::regs::REGS.iter())
        .chain(crate::course::sec_terms::SEC_TERMS.iter())
        .chain(crate::course::arm32_terms::ARM32_TERMS.iter())
        .chain(crate::course::gas_terms::GAS_TERMS.iter())
        .chain(crate::course::laurie_terms::LAURIE_TERMS.iter())
        .find(|t| t.key == key)
}

/// Where a system gets GNU binutils (`as` and `ld`): the package for the
/// x86-64 course, the package for the Arm course, and the prefix of the Arm
/// programs' names (`aarch64-linux-gnu-` + `as`). Checked against each
/// distribution's package index, 2026-12-24.
pub struct Binutils {
    pub system: &'static str,
    pub intel: &'static str,
    pub arm: &'static str,
    pub arm_prefix: &'static str,
}

pub static BINUTILS: [Binutils; 6] = [
    Binutils {
        system: "NixOS",
        intel: "binutils-unwrapped",
        arm: "pkgsCross.aarch64-multiplatform.buildPackages.binutils-unwrapped",
        arm_prefix: "aarch64-unknown-linux-gnu-",
    },
    Binutils {
        system: "Debian, Ubuntu",
        intel: "binutils",
        arm: "binutils-aarch64-linux-gnu",
        arm_prefix: "aarch64-linux-gnu-",
    },
    Binutils {
        system: "Fedora",
        intel: "binutils",
        arm: "binutils-aarch64-linux-gnu",
        arm_prefix: "aarch64-linux-gnu-",
    },
    Binutils {
        system: "RHEL, Rocky, Alma",
        intel: "binutils",
        arm: "binutils-aarch64-linux-gnu (from EPEL)",
        arm_prefix: "aarch64-linux-gnu-",
    },
    Binutils {
        system: "Arch",
        intel: "binutils",
        arm: "aarch64-linux-gnu-binutils",
        arm_prefix: "aarch64-linux-gnu-",
    },
    Binutils {
        system: "openSUSE",
        intel: "binutils",
        arm: "cross-aarch64-binutils",
        arm_prefix: "aarch64-suse-linux-",
    },
];

/// Said under the table: Windows has no row because its own GNU tools
/// cannot make these programs.
pub const BINUTILS_WINDOWS: &str = "Windows: these tools make Linux programs - programs that ask Linux for everything through system calls, the courses' among them - so on Windows they run inside WSL, with a Linux distribution from the table installed there. The GNU tools for Windows itself (MSYS2, MinGW) make Windows programs, which Linux programs are not.\n\nA different name or folder is set in the app's settings: `HW_APP_INTEL_AS`, `HW_APP_INTEL_LD`, `HW_APP_ARM_AS`, `HW_APP_ARM_LD`.";

/// The terms whose modal shows the BINUTILS table: the program's own name.
pub fn binutils_tool(key: &str) -> Option<&'static str> {
    ["as", "ld"].into_iter().find(|k| *k == key)
}

/// Terms too long for the normal modal width: they open across the window
/// (CLAUDE.md: modals should not scroll).
pub const WIDE: &[&str] = &[
    "entry-label",
    "readelf",
    "microcode",
    "spectre-v2",
    "speculative-execution",
    "kpti",
    "user-registers",
    "cache-lookup",
    "address-space",
    "load",
    "store",
    "chip",
    "smt",
    "smt-name",
    "coarse-mt",
    "fine-mt",
    "physical-register",
    "register-allocation",
    "linear-scan",
    "variable",
    "context-switch",
    "debugger",
    "jit",
    "gcc",
    "clang",
    "register-set",
    "register-part",
    "register-job",
    "gdb",
    "segmentation",
    "page-table",
    "paging",
    "tlb",
    "page-fault",
    "swap",
    "page-rights",
    "copy-on-write",
    "elf",
    "pe",
    "section",
    "stack",
    "mmap",
    "mprotect",
    "vma",
    "nx-bit",
    "user-mode",
    "fault-address",
    "tlb-shootdown",
    "interrupt",
    "wx",
    "smep-smap",
    "protection-keys",
    "pte-flags",
    "rodata",
    "data-section",
    "bss",
    "system-call",
    "access-violation",
    "kernel",
];

/// Whether a term's modal shows the BINUTILS table: the programs' own
/// terms (one row each) and the packages' (both programs).
pub fn shows_binutils(key: &str) -> bool {
    binutils_tool(key).is_some() || matches!(key, "binutils" | "cross-binutils")
}

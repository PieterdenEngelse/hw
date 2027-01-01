//! The security pages, opened from the header's Sec menu: /sec/linux and
//! /sec/windows, a tile per topic, each opening /sec/:system/:topic. Written
//! for someone who writes assembly: what a program meets, and why.
//!
//! From knowledge, not checked against sources, except (all on x86-64
//! NixOS, GNU as and ld 2.46, Linux 6.18, 2026-12-27): a program linked
//! without a `.note.GNU-stack` section gets no GNU_STACK program header at
//! all, and no warning; it loads at the fixed address 0x400000 (ELF type
//! EXEC); its stack is not executable - `push $0xc3; call *%rsp` ends in
//! SIGSEGV, while the same program linked with `-z execstack` (GNU_STACK
//! RWE) runs it, and with `-z noexecstack` (RW) also gets SIGSEGV; and
//! `mov ax, cs; and eax, 3` gives 3.
use crate::app::Route;
use crate::components::{plain, RichText, Tile, TileGrid, NOTE_CLASS};
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

pub struct SecSystem {
    pub slug: &'static str,
    pub title: &'static str,
    pub intro: &'static str,
    pub topics: &'static [SecTopic],
    /// The tools the system's pages use, on /sec/:system/tools; the
    /// header's Tools link shows only when there are some.
    pub tools: &'static [SecTool],
    /// Apps for security work, on /sec/:system/apps, each with a page of
    /// its own; the Tools page's Apps link shows only when there are some.
    pub apps: &'static [SecApp],
}

/// An app on a system's Apps page: a tile there, and a page of its own
/// with an Install tile, which opens the install page.
pub struct SecApp {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
    /// Where the app lives, shown as a link on the install page.
    pub url: &'static str,
    /// The Install tile's one-line summary.
    pub install_summary: &'static str,
    /// How to install it and make it work: (heading, RichText) sections -
    /// general ones and one per operating system - in newspaper columns.
    pub install: &'static [(&'static str, &'static str)],
}

/// A row on a system's Tools page; every cell is RichText.
pub struct SecTool {
    /// The program, as a link to its modal.
    pub name: &'static str,
    /// What it shows or does, and which page uses it.
    pub what: &'static str,
    /// Its package on each distribution.
    pub package: &'static str,
    /// What does the same on Windows.
    pub windows: &'static str,
}

pub struct SecTopic {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
    /// RichText: paragraphs flow in newspaper columns on the topic's page.
    pub body: &'static str,
    /// Subtopics with a page of their own (/sec/:system/:topic/:sub),
    /// shown as tiles under the body.
    pub subs: &'static [SecSub],
    /// A table under the body, when the topic has one.
    pub table: Option<SecTable>,
}

/// Three columns of RichText cells under a page's body.
pub struct SecTable {
    pub head: [&'static str; 3],
    pub rows: &'static [(&'static str, &'static str, &'static str)],
}

/// A subtopic: a tile on its topic's page, and a page of its own.
pub struct SecSub {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub info: &'static str,
    pub body: &'static str,
    /// A table under the body, when the subtopic has one.
    pub table: Option<SecTable>,
}

pub static SYSTEMS: [SecSystem; 2] = [
    SecSystem {
        slug: "linux",
        title: "Linux",
        intro: "What protects a Linux system from a program, and programs from each other - seen from assembly, where every one of these protections shows: in the page rights of your code, the addresses it gets, the instructions a compiler adds, and the system calls it may make. It applies to every distribution and every processor family; where they differ, the page says so.",
        topics: &LINUX_TOPICS,
        tools: &LINUX_TOOLS,
        apps: &LINUX_APPS,
    },
    SecSystem {
        slug: "windows",
        title: "Windows",
        intro: "What protects a Windows system from a program, and programs from each other - seen from assembly: the rights of a program's memory, the addresses it gets, what the linker and compiler add, and what Windows checks before it runs a new .exe. Linux programs in WSL follow the Linux page instead.",
        topics: &WINDOWS_TOPICS,
        tools: &[],
        apps: &[],
    },
];

/// The Privilege levels tile on Linux's Kernel and user mode page.
const PRIVILEGE_LEVELS: SecSub = SecSub {
    slug: "privilege-levels",
    title: "Privilege levels",
    summary: "Rings on x86, exception levels on Arm, modes on RISC-V: how every processor family separates the kernel from programs, and what sits below the kernel.",
    info: "The privilege levels of every processor family Linux runs on: where x86's rings come from, how the processor knows which ring code runs in, how a program crosses into ring 0 and back, hypervisors and firmware below ring 0, and the privilege levels of AArch64, RISC-V, PowerPC, s390x, MIPS and LoongArch.",
    body: "Every processor family Linux runs on has privilege levels, under different names: [[rings]] on x86, [[exception-levels|exception levels]] on AArch64, modes on [[riscv-modes|RISC-V]] and [[mips-modes|MIPS]], [[ppc-states|states]] on PowerPC and s390x - the last paragraphs go through them. x86's are the best known: four privilege levels, numbered 0 to 3 and drawn as rings: 0 in the middle, the most trusted, 3 outside. The idea is older than x86 - [[multics|Multics]], in the 1960s, had eight rings - and arrived in x86 with the [[x86-generations|80286]] (1982), in full with the [[x86-generations|386]]. The ring code runs in is the [[cpl|current privilege level]], CPL, kept in the lowest two bits of the [[x86-seg|code segment register]] `cs`. A program can read it: `mov ax, cs` followed by `and eax, 3` leaves 3 in a Linux program, and the program then exiting with that number shows `echo $?` → 3 (tried on x86-64 Linux).\n\nOnly rings 0 and 3 are used, by Linux, Windows and the BSDs alike. Rings 1 and 2 were meant for drivers and services, but [[paging]], which every modern system relies on, knows only two kinds of page - user and supervisor, [[page-rights|the U/S bit]] in each [[page-table|page table]] entry - and rings 0, 1 and 2 all count as supervisor. Other processor families have only two levels for this anyway, so portable kernels use two. In 64-bit mode the [[x86-seg|segment-based protections]] that made rings 1 and 2 useful are mostly gone.\n\nMoving between rings happens only at doors the kernel sets up. Going in: [[syscall-instr|syscall]] jumps to the address in a [[msr|model-specific register]] the kernel filled at boot, switching to ring 0 in one step; an [[interrupt]] or an exception - a [[page-fault|page fault]], a division by zero - does the same through the [[idt|interrupt descriptor table]]. Going out: [[syscall-instr|sysret]] or [[iretq]] return to ring 3 and to the program's own address. An instruction that needs ring 0 - [[privileged-instr|hlt]], [[privileged-instr|cli]], writing [[privileged-instr|cr3]], reading a model-specific register with [[privileged-instr|rdmsr]] - raises a [[gpf|general protection fault]] in ring 3, which Linux turns into [[signal|SIGSEGV]]. [[port-io|in]] and [[port-io|out]] to device ports depend on [[port-io|IOPL]], two bits in [[rflags]] that only ring 0 can set.\n\nBelow ring 0, informally numbered negative, sit levels the kernel does not control. Ring -1 is a hypervisor using the processor's virtualization ([[vmx|VMX root mode]], [[vmx|AMD-V]]): it runs guest kernels in their own ring 0 and catches what they must not do - [[kvm|KVM]] and [[hyper-v|Hyper-V]] live here. Ring -2 is [[smm|System Management Mode]], firmware code the processor switches to on a special interrupt, invisible to the operating system. People call the [[intel-me|Intel Management Engine]] and AMD's [[intel-me|Platform Security Processor]] ring -3: separate small processors on the chipset or chip, with their own firmware.\n\nThe other families have the same idea under other names, mostly with fewer levels. AArch64 has [[exception-levels|exception levels]]: EL0 for programs, EL1 for the kernel, EL2 for a hypervisor, EL3 for the secure monitor firmware. 32-bit Arm has user mode and [[arm32-modes|several privileged modes]]. RISC-V has [[riscv-modes|U]] (user), [[riscv-modes|S]] (supervisor, the kernel) and [[riscv-modes|M]] (machine, the firmware), plus [[riscv-modes|H]] for hypervisors. PowerPC distinguishes [[ppc-states|problem state]] (user), supervisor and hypervisor; s390x [[ppc-states|problem state and supervisor state]], a bit in the [[psw|PSW]]; MIPS [[mips-modes|user, supervisor and kernel modes]]; LoongArch [[loongarch-plv|four privilege levels PLV0-PLV3]] like x86, of which Linux uses PLV0 and PLV3.\n\nHow to see it: in [[gdb]], `p $cs & 3` prints the ring of a stopped program, 3; on AArch64 the current level is in a system register, [[current-el|CurrentEL]], that user code cannot read at all - trying `mrs x0, CurrentEL` in a program ends it with an illegal instruction ([[signal|SIGILL]]).",
    table: None,
};

/// The User-mode and system registers tile on Linux's Kernel and user mode page.
const REGISTERS: SecSub = SecSub {
    slug: "registers",
    title: "User-mode and system registers",
    summary: "Which registers a program may use and which only the kernel may touch, on every processor family Linux runs on - and how every program gets registers of its own although a core has only one set.",
    info: "A core's one set of registers shared by all programs through the context switch, the user-mode registers a program may use, the system registers only the kernel may use, what happens when a program tries, and a table for all nine processor families.",
    body: "A core has one set of registers, and every program that runs on it uses that same set, one after the other. A program seems to have registers of its own because the kernel swaps their contents at every [[context-switch|context switch]]: when a timer [[interrupt]] or a system call takes the core into the kernel, the kernel stores the program's register values in memory, loads those of the next program, and returns to user mode. The next program carries on exactly where it stopped. So \"its own registers\" means its own register contents - in the registers while it runs, parked in kernel memory while it waits. On x86-64 the kernel saves the vector registers with `xsave`, a single instruction for all of [[xmm]], [[ymm]] and [[zmm]] at once.\n\nThe register set has two parts. The [[user-registers|user-mode registers]] - the [[general-registers|general registers]], stack pointer, instruction pointer, the flags a calculation sets, the [[vector-registers|floating-point and vector registers]] - hold only the program's own data: nobody else depends on them, so a program may use them freely; that is what assembly programs do all day. The [[user-registers|system registers]] steer the whole machine: which [[page-table|page table]] is active and so which memory exists, where interrupts and system calls jump, whether interrupts are on, whether protection is on at all. A program that could write the page-table register could map in another program's memory, so only the kernel may touch them.\n\nA program that tries anyway runs an instruction the processor refuses at its [[user-mode|privilege level]]: `mov cr3, rax` on x86-64 raises a [[gpf|general protection fault]] and Linux ends the program with [[signal|SIGSEGV]]; `msr ttbr0_el1, x0` on AArch64, `csrw satp, a0` on RISC-V and their counterparts on the other families raise an illegal-instruction or privileged-instruction exception, which Linux turns into [[signal|SIGILL]].\n\nSome registers are mixed. In [[rflags]] a program sets carry and zero with every `add`, but `popf` silently leaves IF (interrupts on) and IOPL unchanged in ring 3. The thread pointer - [[fs-gs|fs]] on x86-64, `tpidr_el0` on AArch64, `tp` on RISC-V - is a user register a program may read, while Linux sets it for each thread; on x86-64 a program asks with the `arch_prctl` system call, or writes it itself with `wrfsbase` where the processor and Linux (5.9 and later) allow it. Time counters such as `rdtsc` on x86, `cntvct_el0` on AArch64 and `rdtime` on RISC-V and LoongArch are readable from user mode because the kernel allows it - it can switch that off.\n\nThe memory half works the same way: a program's memory is the pages the kernel put into its page table. Any other address does not exist for it, and touching one is a [[page-fault|page fault]] that ends in SIGSEGV.\n\nHow to see it: `info registers` in [[gdb]] shows the user-mode registers of a stopped program - gdb reads them from the copy the kernel saved, with the `ptrace` system call. The system registers do not appear: a program, a debugger included, cannot read them.",
    table: Some(SecTable {
        head: ["Family", "A program may use", "Only the kernel may use"],
        rows: &[
        ("x86-64", "[[rax]] … [[r8-r15|r15]], [[rsp]], [[rip]] (by jumping), [[rflags]] except IF and IOPL, [[xmm]]/[[ymm]]/[[zmm]], [[x86-k|k0-k7]], [[x87]], [[fs-gs|fs and gs]]", "`cr0`, `cr2`, `cr3` (page table), `cr4`, `cr8`; the [[msr|model-specific registers]]; `gdtr`, `idtr` ([[idt|interrupt table]]), `tr`; debug registers `dr0`-`dr7`"),
        ("x86 (32-bit)", "[[i386-gp|eax … edi]], [[i386-esp|esp]], [[i386-eip|eip]], eflags except IF and IOPL, [[x87]], [[mmx]], [[xmm]]", "the same control, model-specific, table and debug registers as x86-64, 32 bits wide"),
        ("AArch64", "[[a64-x|x0-x30]], [[a64-sp|sp]], [[pc]], the NZCV flags of [[pstate]], [[a64-v|v0-v31]], [[sve-z|SVE z]] and [[sve-p|p]] registers, `fpcr`/`fpsr`, `tpidr_el0`", "the `_EL1` [[msr|system registers]]: `ttbr0_el1`/`ttbr1_el1` (page tables), `tcr_el1`, `sctlr_el1`, `vbar_el1` (exception table), `esr_el1`, `elr_el1`, `spsr_el1`; [[current-el|CurrentEL]]"),
        ("Arm 32-bit", "[[arm32-r|r0-r12]], [[arm32-sp|sp]], [[arm32-lr|lr]], [[arm32-pc|pc]], the flags of [[cpsr]], [[vfp|VFP and NEON registers]], `fpscr`", "the mode and interrupt bits of [[cpsr]], `spsr`, the [[arm32-modes|banked registers]] of the other modes, the CP15 registers (`sctlr`, `ttbr0`/`ttbr1`, `vbar`) reached with `mcr`/`mrc`"),
        ("RISC-V", "[[rv-x|x1-x31]], [[rv-pc|pc]], [[rv-f|f0-f31]] and `fcsr`, [[rv-v|v0-v31]], [[rv-gp-tp|tp]]; the counters `cycle`, `time`, `instret` if the kernel allows", "the supervisor [[rv-csr|CSRs]]: `satp` (page table), `sstatus`, `stvec` (trap entry), `sepc`, `scause`, `sie`; the machine CSRs (`mstatus`, `mtvec` …) belong to the firmware, not even to the kernel"),
        ("PowerPC / POWER", "[[ppc-r|r0-r31]], [[ppc-lr|LR]], [[ppc-ctr|CTR]], [[ppc-cr|CR]], [[ppc-xer|XER]], [[ppc-f|f0-f31]], [[ppc-vs|vs0-vs63]], `fpscr`; the time base (read)", "the machine state register (MSR - PowerPC's name, not x86's), `srr0`/`srr1`, `sprg0-3`, `dar`, `dsisr`, the page-table registers; hypervisor registers such as `lpcr` only in hypervisor state"),
        ("s390x (IBM Z)", "[[s390-r|%r0-%r15]], [[s390-a|%a0-%a15]], [[s390-f|%f0-%f15]], [[s390-v|%v0-%v31]], `fpc`; the condition code and program mask in the [[psw|PSW]]", "the control registers `%c0-%c15` (address spaces, page-table origins), the rest of the [[psw|PSW]] (state, key, interrupt masks), the prefix register"),
        ("MIPS", "[[mips-r|$0-$31]], [[mips-hilo|HI and LO]], [[mips-f|$f0-$f31]] and `fcsr`, [[pc]]; the thread pointer through `rdhwr $29`", "the coprocessor 0 registers, reached with `mfc0`/`mtc0`: `Status`, `Cause`, `EPC`, `BadVAddr`, `EntryHi`/`EntryLo` and the other TLB registers, `Count`/`Compare`"),
        ("LoongArch", "[[la-r|$r0-$r31]], [[la-f|$f0-$f31]], [[la-fcc|$fcc0-$fcc7]], `fcsr`, [[la-vr|$vr]] and [[la-xr|$xr]] vectors; the stable counter through `rdtime`", "the CSRs, reached with `csrrd`/`csrwr`: `CRMD` (current mode), `PRMD`, `ESTAT`, `ERA`, `EENTRY` (exception entry), `PGDL`/`PGDH` (page tables), the TLB CSRs"),
    ],
    }),
};

/// The tools the Linux security pages use. Package names from knowledge,
/// not checked against each distribution's index.
/// The apps on the Linux Apps page. Strix's install steps are from its
/// README and CONTRIBUTING.md (2026-12-29) and from installing 1.8.1 on
/// NixOS; the pipx and uv tool commands and the Windows paragraph are
/// inferred, not tried. Vaultwarden's from its README and wiki
/// (2026-12-29, release 1.38.0); the NixOS, Arch and Windows parts and
/// ADMIN_TOKEN and SIGNUPS_ALLOWED are from knowledge; nothing of it was
/// installed here. Bitwarden clients' from the repo, bitwarden.com/download
/// and its help pages (2026-12-29); the NixOS, Arch, macOS and phone-store
/// parts are from knowledge, and none of the clients was installed here.
/// Infisical's from its README and self-hosting, environment-variable and
/// CLI docs (2026-12-29, v0.167.32); the NixOS CLI package (0.41.90 in
/// nixos-26.05), --domain and the SSL_CERT_FILE need were tried here against
/// the local server; Caddy's HTTPS line and the backup paragraph are from
/// knowledge. Nuclei's from its README and install and running docs
/// (2026-12-29); the NixOS package (3.11.1 in nixpkgs) was run here with
/// `-version` and `-h`, nothing was scanned; the distribution packages other
/// than NixOS and the Windows paths are from knowledge. authentik's from its
/// README and its Compose, configuration, reverse-proxy, email, upgrade and
/// backup docs (2026-12-29, docs 2026.11); the nixpkgs packages (2025.12.6)
/// and the missing NixOS module were looked up here, nothing was installed;
/// the initial-setup path, the pg_dump line, the per-distribution packages,
/// authentik-nix and Windows are from knowledge.
/// ZAP's from its README, download page, Getting Started and Docker docs
/// (2026-12-29, release 2.17.1); the nixpkgs package (2.17.0) was looked
/// up here, nothing was installed; port 8080, the certificate menu path,
/// Kali's and the AUR package, the Java package names and Protected mode
/// are from knowledge.
/// CrowdSec's from its README and its Linux, Windows, Console and
/// firewall-component docs (2026-12-29); the NixOS module (1.7.8 in nixpkgs)
/// was read here, nothing was installed; the cscli commands beyond console
/// and bouncers, online_client, the default whitelist, the AUR, the Docker
/// image, the Windows event sources and macOS are from knowledge.
/// garak's from its README, pyproject.toml (0.18.1.pre1, Python 3.11+) and
/// its docs' setup, first-scan and configuration pages (2026-12-29); it is
/// not in nixpkgs and nothing was installed; the per-distribution Python
/// versions, the NixOS nix-ld route, the HTML report, the azure and litellm
/// targets, the REST file's contents and the Windows paths are from knowledge.
/// Per-system package names checked 2026-12-29 against nixpkgs (nixos-26.05:
/// vaultwarden 1.37.4, bitwarden-desktop 2026.8.0, bitwarden-cli 2026.4.2,
/// infisical 0.41.90, python3Packages.pipx), Arch (extra: vaultwarden 1.38.0,
/// vaultwarden-web, bitwarden, bitwarden-cli, python-pipx, docker, podman),
/// Debian (docker.io, pipx, podman) and Fedora (pipx, podman, moby-engine).
/// openSUSE names and the macOS lines are from knowledge.
/// NetBird's from its README and docs (2026-12-29, v0.86.1); nixpkgs
/// netbird and netbird-ui 0.71.4 and its absence from Arch's official
/// repositories checked the same day.
/// TruffleHog's from its README (2026-12-29, v3.101.0); nixpkgs 3.95.3 run
/// here with --version, Debian (sid only, 3.60.0) and its absence from
/// Arch's official repositories and Fedora checked the same day; the Windows
/// release program is from knowledge.
/// Semgrep's from its README, release page and docs (2026-12-29, 1.190.0);
/// nixpkgs 1.161.0 run here (-e '$X == $X', --metrics=off, --error: one
/// finding, exit 1), PyPI (1.190.0, Python >=3.10) and its absence from
/// Debian, Fedora and Arch's official repositories checked the same day.
/// Wazuh's from its README, release page and 5.x docs (2026-12-29, v5.0.0);
/// the agent commands (APT, DNF, ZYpp), the Docker steps and the agent
/// container copied from the Linux-agent and Docker pages' own code blocks;
/// its absence from nixpkgs (package and NixOS module) and from
/// Arch's official repositories checked the same day.
/// Prowler's from its README, release page and docs (2026-12-29, 5.55.0);
/// nixpkgs 5.12.3 run here (-v, aws --list-services, no account), PyPI
/// (5.55.0, Python >=3.10,<3.14), both Docker Hub images' `stable` tag, and
/// its absence from Debian, Fedora and Arch checked the same day; the
/// Windows pip line is inferred.
/// Comp AI's from its README, SELF_HOSTING.md, docker-compose.yml and docs
/// (self-hosting, env reference, device agent; 2026-12-29); the release list
/// (v3.111.1, 2026-08-05), the AGPL-3.0 license and the last push
/// (2026-12-28) checked through GitHub's API, its absence from nixpkgs the
/// same day; the Docker and PostgreSQL package names checked 2026-12-30
/// against Debian, Ubuntu (Launchpad), Fedora, Arch, openSUSE Tumbleweed's
/// repository and nixpkgs (bun).
static LINUX_APPS: [SecApp; 15] = [SecApp {
    slug: "strix",
    title: "Strix",
    summary: "Open-source AI agents that attack your own app the way a penetration tester would, and prove each hole they find.",
    info: "Strix (Apache-2.0) runs AI agents in a Docker sandbox against a web app, a code folder or an API: they explore it, try attacks, and report each vulnerability with a working proof. It needs Docker or Podman and a key for an AI model.",
    url: "https://github.com/usestrix/strix",
    install_summary: "Where to get it, the container engine and AI model it needs, and how to start a run - per distribution and on Windows.",
    install: &[
        ("What it needs", "Strix is a Python program (Python 3.12 or newer). It runs its agents and their attack tools in a container, so it needs Docker or Podman, and it downloads that container image on the first run. And it needs an AI model to drive it, with a key for that model's provider."),
        ("Every Linux distribution", "Three ways to get it. From its PyPI package `strix-agent`: `pipx install strix-agent` or `uv tool install strix-agent`. With its install script, `curl -sSL https://strix.ai/install | bash` - read the script before running it, since it runs whatever it contains. Or from source: `git clone --depth 1 https://github.com/usestrix/strix.git`, then in that folder `uv sync --frozen --no-dev`, which puts it and its pinned packages in `.venv` and the program at `.venv/bin/strix`. `strix --version` checks it.\n\nPodman works in Docker's place through its socket: `systemctl --user enable --now podman.socket`, then `export DOCKER_HOST=unix://$XDG_RUNTIME_DIR/podman/podman.sock` in the shell that starts Strix. With Docker, the user must be in the `docker` group."),
        ("Debian and Ubuntu", "`sudo apt install pipx docker.io`, then `sudo usermod -aG docker $USER` and log out and in again, then `pipx install strix-agent`. Podman instead of Docker: `sudo apt install podman` and the socket from the section above."),
        ("Fedora and RHEL", "`sudo dnf install pipx`, then `pipx install strix-agent`. Podman is already installed on Fedora and RHEL: switch its socket on as above. Docker itself is the package `moby-engine` on Fedora."),
        ("Arch", "`sudo pacman -S python-pipx docker`, `sudo systemctl enable --now docker`, add yourself to the `docker` group, then `pipx install strix-agent`."),
        ("openSUSE", "`sudo zypper install docker`, `sudo systemctl enable --now docker`, add yourself to the `docker` group, then install Strix with pipx or from source as above."),
        ("NixOS", "There is usually no `uv` installed: `nix run nixpkgs#uv -- sync --frozen --no-dev --python \"$(command -v python3)\"` borrows it for the source install. Set `UV_PYTHON_DOWNLOADS=never` so uv uses the system's Python instead of downloading one, which NixOS cannot start without nix-ld. `pipx` is `python3Packages.pipx`.\n\nDocker is `virtualisation.docker.enable = true;` in the configuration; Podman's socket works as above. A clone inside another git repository - a tools folder, say - shows as untracked there: add it to that repository's `.gitignore`, or a `git add -A` takes its lock file and `.venv` along."),
        ("An AI model", "Strix will not start without two settings: `STRIX_LLM`, the provider and model (`anthropic/claude-opus-5-5`, `openai/...`, `openrouter/...`), and `LLM_API_KEY`, that provider's key - `export` both, and keep the key out of files others can read. A local model works too: `LLM_API_BASE` points at Ollama or LM Studio. Strix saves its settings in `~/.strix/cli-config.json`. Every run costs model use; `--max-budget` caps it in dollars."),
        ("Running it", "`strix --target http://localhost:3400` attacks a running web app, `--target ./folder` reads source code, and several `--target` options test together. `-n` runs without the interactive screen, `--instruction` gives it a task in words (a login to use, a part to focus on), `-m quick` makes a short run. Results go to `strix_runs/` in the folder it was started from; `strix view` shows them. Strix really attacks: point it only at systems you own or have written permission to test."),
        ("Windows", "Strix is a Python program, so it should run with Docker Desktop and `pipx install strix-agent` in PowerShell - not tried here. The surer way is inside WSL, with Docker or Podman there, exactly as on Ubuntu above."),
        ("macOS", "`brew install pipx`, then `pipx install strix-agent`, with Docker Desktop or Podman Desktop running - not tried here."),
    ],
}, SecApp {
    slug: "vaultwarden",
    title: "Vaultwarden",
    summary: "Your own password-manager server: a small Rust program that the official Bitwarden apps and browser extensions sync with.",
    info: "Vaultwarden (AGPL-3.0, formerly bitwarden_rs) is an unofficial server for the Bitwarden password manager, written in Rust: it speaks the same API as Bitwarden's own server, so the official apps work with it, but it needs about 10 MB of RAM instead of a whole stack. Not affiliated with Bitwarden, Inc.",
    url: "https://github.com/dani-garcia/vaultwarden",
    install_summary: "Running it in a container or from a package, the HTTPS it needs, its settings, and connecting the Bitwarden apps - per distribution and on Windows.",
    install: &[
        ("What you get", "One program that keeps everyone's encrypted vaults in a database (SQLite by default, or MySQL/MariaDB, or PostgreSQL) and serves the web vault, the Bitwarden website in your browser. The passwords are encrypted on each device before they reach it; the server never sees them in plain text. Release 1.38.0 (December 2026) is needed for Bitwarden apps 2026.12.0 and later."),
        ("In a container, on every system", "The way the project recommends. `docker pull vaultwarden/server:latest`, then `docker run --detach --name vaultwarden --env DOMAIN=\"https://vw.example.com\" --volume /vw-data/:/data/ --restart unless-stopped --publish 127.0.0.1:8000:80 vaultwarden/server:latest`. `podman` takes the same commands. Everything it stores lands in `/vw-data/` on the host - that folder is what to back up. The port is open on the machine itself only; the HTTPS proxy reaches it there. The same as a `compose.yaml` with `docker compose up -d` is in the README. The image also holds the web vault."),
        ("NixOS", "`services.vaultwarden.enable = true;` with `services.vaultwarden.config = { DOMAIN = \"https://vw.example.com\"; ROCKET_ADDRESS = \"127.0.0.1\"; ROCKET_PORT = 8222; };` - a systemd service with the web vault included. Mind the version: NixOS 26.05 carries Vaultwarden 1.37.4, older than the 1.38.0 that Bitwarden apps 2026.12.0 and later need; the container image is current.\n\nOr the container as a rootless Podman user service, with the certificate made by a small NixOS unit and the key owned by your user so the container can read it - the way it runs on the machine this app was written on."),
        ("Arch", "`sudo pacman -S vaultwarden vaultwarden-web` (1.38.0 and web vault 2026.11.5 in extra), set `DOMAIN` and the other settings in the package's environment file, then `sudo systemctl enable --now vaultwarden`."),
        ("Debian, Ubuntu, Fedora, RHEL and openSUSE", "No package of their own: use the container - `sudo apt install docker.io` or `podman` on Debian and Ubuntu, Podman already on Fedora and RHEL (or `moby-engine` for Docker), `docker` on openSUSE.\n\nFrom source on any of them: `cargo build --features sqlite --release` (or `mysql`, `postgresql`, several joined by commas) gives `target/release/vaultwarden`; on Debian and Ubuntu it needs `build-essential pkg-config libssl-dev libsqlite3-dev`, and the web vault is a separate download from the `bw_web_builds` project."),
        ("HTTPS is required", "The web vault and the apps use the browser's Web Crypto, which works only over HTTPS, so plain `http://` to anything but the same machine fails. The project recommends a reverse proxy in front: Caddy is the simplest, since it gets a Let's Encrypt certificate itself - `vw.example.com { reverse_proxy 127.0.0.1:8000 }` in its Caddyfile; nginx or Apache with certbot works too. Vaultwarden's own TLS (`ROCKET_TLS`) takes only RSA keys, and a certificate from a private CA is advised against for phones: their apps may refuse it."),
        ("On your own machine, http or https", "`http://localhost:8000` (with `DOMAIN=http://localhost:8000`) is enough in principle, since browsers treat `localhost` as secure. But a browser that once got an \"always use HTTPS\" rule (HSTS) for `localhost` from another local service turns every `http://localhost` address into `https://`, and the page then never reaches the server; in Chrome, `chrome://net-internals/#hsts`, Delete domain security policies, `localhost` removes the rule, until the next service sets it again.\n\nThe lasting way is HTTPS: a certificate for `localhost` and `127.0.0.1` from a certificate authority your browser trusts, with an RSA key, mounted into the container - `--volume /path/to/tls:/ssl:ro --env 'ROCKET_TLS={certs=\"/ssl/cert.pem\",key=\"/ssl/key.pem\"}' --env DOMAIN=https://localhost:8000`. In a rootless Podman container the key must belong to your own user, or the container cannot read it. Plain http then stops answering on that port."),
        ("Settings", "Environment variables, or a `.env` file beside the program. `DOMAIN` is the address people use, with `https://` - without it some things break without a clear error. `ADMIN_TOKEN` switches on the admin page at `/admin`; `vaultwarden hash` turns a password into the hashed form to put there. `SIGNUPS_ALLOWED=false` stops strangers creating accounts once yours exist. `ROCKET_ADDRESS` and `ROCKET_PORT` say where it listens. A container picks up changed variables only when it is recreated."),
        ("Making it work, step by step", "Step 1, your account: open the server's address in your browser and click Create account, enter your email and name, and choose a strong master password. Write it down somewhere safe: nobody can recover it, the server included. Log in once on that page to check it works.\n\nStep 2, the browser extension: in your browser's add-on store - the Chrome Web Store, Firefox Add-ons, Edge Add-ons - search for Bitwarden Password Manager, published by Bitwarden Inc., and add it. Pin it to the toolbar so its icon stays visible.\n\nStep 3, point it at your server: click the Bitwarden icon; on the login screen open Logging in on and choose Self-hosted, enter the server's address (the `DOMAIN` value, such as `https://localhost:8000`) as Server URL, and Save. Log in with your email and master password. The extension now saves and fills in logins, and everything is stored on your own server.\n\nStep 4, close sign-ups: once your account exists, add `--env SIGNUPS_ALLOWED=false` and recreate the container (or restart its service). Anyone who reaches the page could otherwise make an account; afterwards a new registration gets \"Registration not allowed\". Invite others, if needed, from the admin page.\n\nStep 5, back up: stop the server, copy the whole data folder - `/vw-data/` in the container command: `db.sqlite3` with its `-wal` and `-shm` files, `rsa_key.pem`, attachments - to a folder only you can read, and start it again. Copying while it runs can catch the database half-written. Keep a copy on another disk or machine too.\n\nStep 6, bring in your passwords: in Chrome, Settings, Passwords (Google Password Manager), Settings, Export passwords gives a CSV file; Firefox exports from about:logins, the menu, Export logins. In the web vault, Tools, Import data, choose the format (Chrome (csv), Firefox (csv)) and the file. Then delete the CSV and empty the trash: it holds every password in plain text. Turn off the browser's own password saving afterwards, so the two do not compete.\n\nStep 7, optional, the command line: install `bw` (see the Bitwarden clients app) and run `bw config server` with the server's address, then `bw login`."),
        ("Connecting the apps", "The official Bitwarden apps work: browser extensions, desktop (Linux, Windows, macOS), Android and iOS, and the `bw` command-line client. In each, before logging in, choose self-hosted at the server choice and enter the `DOMAIN` address. Problems go to Vaultwarden's project, not to Bitwarden's support."),
        ("Worth knowing", "A certificate for `localhost` serves only that machine: phones and other computers need one for a name they reach, such as `nixos.local`, from a certificate authority installed on each of them, or a reverse proxy such as Caddy with a Let's Encrypt certificate for a real domain. The admin page `/admin` is off until `ADMIN_TOKEN` is set."),
        ("Windows", "The server runs in Docker Desktop with the same `docker run` command, or inside WSL as on Ubuntu; the project documents no Windows program of its own. The Bitwarden apps on Windows connect to it like any other."),
        ("macOS", "The server runs in Docker Desktop or Podman Desktop with the same command. The Bitwarden apps on macOS connect to it like any other."),
    ],
}, SecApp {
    slug: "bitwarden-clients",
    title: "Bitwarden clients",
    summary: "The apps you use a Bitwarden or Vaultwarden server with: browser extension, desktop app, web vault and the bw command line.",
    info: "github.com/bitwarden/clients holds the source of every Bitwarden client except the phone apps: the browser extension, the desktop app (Electron), the web vault and the bw command-line client, written in TypeScript with shared libraries. GPL-3.0, with a few business features under Bitwarden's own license. They work with Bitwarden's servers or your own, such as Vaultwarden.",
    url: "https://github.com/bitwarden/clients",
    install_summary: "Getting the desktop app, the browser extension and the bw command line per system, and pointing each at your own server.",
    install: &[
        ("What is in it", "A client is the program on your side; the server only stores the encrypted vaults. This repository has four: the browser extension, the desktop app, the web vault (the website you log in to - a Vaultwarden server serves a build of it itself), and `bw`, the command line. The phone apps live in their own repositories, `bitwarden/android` and `bitwarden/ios`. Releases are tagged per app, such as `desktop-v2026.11.2` and `cli-v2026.11.2`. Building from source is described on contributing.bitwarden.com; installing a release is the usual way."),
        ("Every Linux distribution", "The desktop app through Flathub: `flatpak install flathub com.bitwarden.desktop`. Or as a Snap: `sudo snap install bitwarden`, then `sudo snap connect bitwarden:password-manager-service` and log out and back in. Or the AppImage from bitwarden.com/download. Only the AppImage, `.deb` and `.rpm` builds, not the Flatpak or Snap, can unlock with your system password or fingerprint, which needs a polkit agent and a secret service such as GNOME Keyring.\n\nThe command line: `npm install -g @bitwarden/cli` with Node.js (it may need your distribution's compiler tools); `sudo snap install bw`; or the single program from bitwarden.com/download - `chmod +x bw` after unpacking. The Flatpak desktop app carries it too: `flatpak run --command=bw com.bitwarden.desktop`. `bw login`, `bw unlock` and `bw get password <name>` let scripts read the vault."),
        ("Debian and Ubuntu", "The `.deb` from bitwarden.com/download: `sudo apt install ./Bitwarden-*.deb` (the file name carries the version). `build-essential` for the npm command line."),
        ("Fedora, RHEL and openSUSE", "The `.rpm` from bitwarden.com/download: `sudo dnf install ./Bitwarden-*.rpm` on Fedora and RHEL, `sudo zypper install ./Bitwarden-*.rpm` on openSUSE."),
        ("Arch", "`sudo pacman -S bitwarden bitwarden-cli` - in extra, a few months behind the newest releases (2026.3.1 and 2026.2.0, with 2026.11.0 in testing). Vaultwarden 1.38.0 is needed for apps 2026.12.0 and later, not the other way round, so older apps work with it."),
        ("NixOS", "`bitwarden-desktop` (2026.8.0 in NixOS 26.05) and `bitwarden-cli` (2026.4.2), in `environment.systemPackages`, home-manager's `home.packages`, or `nix profile install nixpkgs#bitwarden-cli`. With a certificate from your own certificate authority, `bw` needs `NODE_EXTRA_CA_CERTS` set to that CA's `.pem` file."),
        ("The browser extension", "From each browser's own add-on store, on every system: Chrome, Firefox, Edge, Safari, Opera, Brave, Vivaldi, DuckDuckGo and Tor Browser all have it. It fills in logins on web pages and is the client most people use daily."),
        ("Pointing a client at your own server", "Before logging in, each client asks where: in the browser extension and the phone apps choose Self-hosted under Logging in on, in the desktop app under Accessing, and enter the Server URL - your Vaultwarden's address, such as `https://vw.example.com`, or `https://localhost:8000` from the same machine. For the command line: `bw logout`, then `bw config server https://vw.example.com`. With a certificate from your own certificate authority, `bw` needs `NODE_EXTRA_CA_CERTS` set to that CA's `.pem` file; the other clients need the CA trusted by the system or browser. Choosing bitwarden.com or bitwarden.eu there switches back to Bitwarden's own servers."),
        ("Windows", "The installer or a portable version from bitwarden.com/download, the Microsoft Store, or `choco install bitwarden`; `choco install bitwarden-cli` or npm for the command line. It connects to a self-hosted server the same way."),
        ("macOS", "The Mac App Store or a download from bitwarden.com; npm for the command line."),
        ("Phones", "Google Play and Apple's App Store. They connect to a self-hosted server the same way, but only over HTTPS with a certificate the phone trusts."),
    ],
}, SecApp {
    slug: "infisical",
    title: "Infisical",
    summary: "A self-hosted secrets manager: API keys, passwords and certificates for your programs, kept out of code and handed to them at run time.",
    info: "Infisical (MIT, with enterprise features in its ee folders under a separate license) stores the secrets programs need - database passwords, API keys, certificates - per project and environment (development, staging, production), with access rights and a history of every change. Programs get them through its CLI, SDKs or API instead of from .env files in a repository. It runs as one Node.js server with PostgreSQL and Redis beside it.",
    url: "https://github.com/Infisical/infisical",
    install_summary: "Running the server with PostgreSQL and Redis in containers, its keys and settings, the first admin account, and the CLI per system.",
    install: &[
        ("What you get", "A web app where you make projects, each with environments such as development and production, and put secrets in them; folders, access rights per person or machine, a version history of every secret, and audit logs. Programs fetch them with the `infisical` CLI (`infisical run -- npm start` starts a program with its secrets as environment variables), SDKs for many languages, or the API. Version v0.167.32 (December 2026)."),
        ("What it needs", "Three parts: the Infisical server (Node.js, the image `infisical/infisical`, listening on port 8080), PostgreSQL 14 or newer (16 is tested most) and Redis 6.2 or newer, set to keep its data (persistence on, `noeviction`). The project asks for at least 2 cores, 4 GB of RAM and 20 GB of disk for all three on one machine; 8 GB is recommended. Docker 20.10+ with Compose 2, or Podman with `podman-compose`."),
        ("With Docker Compose, on every system", "The documented way. In an empty folder: `curl -o docker-compose.prod.yml https://raw.githubusercontent.com/Infisical/infisical/main/docker-compose.prod.yml` and `curl -o .env https://raw.githubusercontent.com/Infisical/infisical/main/.env.example`, then `chmod 600 .env`. Put fresh keys into `.env` before the first start: `ENCRYPTION_KEY` and `AUTH_SECRET` each from `openssl rand -base64 32`, `POSTGRES_PASSWORD` from `openssl rand -hex 32` (hex, because a `/` breaks the database address). Set `SITE_URL` to the address people will use. Then `docker compose -f docker-compose.prod.yml up -d`; `curl -s http://localhost:80/api/status` checks it.\n\nThe compose file starts the server on port 80 (container 8080), PostgreSQL and Redis, with their data in the volumes `pg_data` and `redis_data`. With Podman the same file runs under `podman-compose`; rootless Podman cannot open port 80, so change the mapping to something like `127.0.0.1:8080:8080`."),
        ("One container, with your own databases", "`docker run -p 80:8080 -e ENCRYPTION_KEY=... -e AUTH_SECRET=... -e DB_CONNECTION_URI=postgresql://user:password@host:5432/infisical -e REDIS_URL=redis://:password@host:6379 -e SITE_URL=https://secrets.example.com infisical/infisical:<version>`, with a version from Docker Hub. The database user must be allowed to create schemas."),
        ("The keys and settings", "`ENCRYPTION_KEY` encrypts every secret in the database: it must be set before the first start, cannot simply be changed later, and without it a database backup is worthless - keep a copy of `.env` somewhere safe and separate. `AUTH_SECRET` signs logins. `SITE_URL` must be exactly the address in the browser, with `http://` or `https://`. `HOST` and `PORT` say where the server listens (`0.0.0.0` for all interfaces in a container). `SMTP_HOST` and the other `SMTP_` settings let it send invitations and password resets; without them nobody can reset a password. `TELEMETRY_ENABLED=false` stops anonymous usage reports."),
        ("HTTPS", "For anything beyond trying it on your own machine, put a reverse proxy with a certificate in front - Caddy (`secrets.example.com { reverse_proxy 127.0.0.1:8080 }`) or nginx - and set `SITE_URL=https://...`, `HTTPS_ENABLED=true` (cookies only over HTTPS; without HTTPS that setting makes logins fail) and `TRUSTED_PROXY_CIDRS` to the proxy's address. The CLI sends secrets in plain text over `http://`."),
        ("On a machine with little memory", "Measured idle, v0.167.32 under rootless Podman: the server about 780 MB, PostgreSQL about 170 MB, Redis 6 MB, a Caddy proxy 23 MB - about 1 GB together, well under the 4 GB the project asks for, though imports and many users take more. Run the four as one pod (`podman pod create --name infisical --publish 127.0.0.1:8443:8443`, then each container with `--pod infisical`, so they reach each other at `localhost`), give each a `--memory` limit (such as 384m for PostgreSQL, 128m Redis, 1200m the server, with `NODE_OPTIONS=--max-old-space-size=768`) so an overrun ends that container rather than your desktop, and start the pod only when needed - a systemd user service that is not enabled, started and stopped by hand. The first start takes about a minute and a half while the server prepares its database. `podman stats` shows the real use."),
        ("Making it work, step by step", "Step 1: open `SITE_URL` and sign up; the first account becomes the server's administrator, so do this before anyone else can reach the page.\n\nStep 2, close sign-ups: Server Console (shown only to administrators), General, Signup mode: Disabled; others then join only by invitation (or through LDAP or SCIM).\n\nStep 3: create a project, pick an environment, and add a secret, such as `DB_PASSWORD`.\n\nStep 4: install the CLI - the sections per system below. Step 5: `infisical login --domain` with your `SITE_URL` (or `export INFISICAL_DOMAIN=...` first), choose the self-hosted instance, log in; `infisical login status` shows the domain. The CLI trusts only the system's certificate authorities: with a certificate from your own CA it answers x509: certificate signed by unknown authority, until `SSL_CERT_FILE` points at that CA's `.pem` (or the CA is added to the system's trust). Put such an `export` line in your shell profile (`~/.bashrc` or `~/.profile`), or the CLI fails again in every new terminal.\n\nStep 6: in a program's folder `infisical init` links it to the project, and `infisical run -- ./prog` starts it with the secrets as environment variables."),
        ("Back up", "The PostgreSQL database (`docker compose -f docker-compose.prod.yml exec db pg_dump -U infisical infisical > infisical.sql`, or the `pg_data` volume with the server stopped) together with `.env`: the dump alone cannot be decrypted without `ENCRYPTION_KEY`. Redis holds queues and caches, not secrets."),
        ("Every Linux distribution", "The server in containers as above. The CLI with `npm install -g @infisical/cli`."),
        ("Debian and Ubuntu", "CLI: `curl -1sLf 'https://artifacts-cli.infisical.com/setup.deb.sh' | sudo -E bash`, then `sudo apt-get update && sudo apt-get install -y infisical`. Read a setup script before piping it into `sudo bash`. Docker: `sudo apt install docker.io`, or `podman`."),
        ("Fedora and RHEL", "CLI: `curl -1sLf 'https://artifacts-cli.infisical.com/setup.rpm.sh' | sudo -E bash`, then `sudo yum install infisical`. Podman is already installed; `podman-compose` runs the compose file."),
        ("Arch", "CLI: the AUR package `infisical-bin` (`yay -S infisical-bin`), not in the official repositories. Docker: `sudo pacman -S docker`, or `podman`."),
        ("NixOS", "CLI: the package `infisical` (0.41.90 in NixOS 26.05): `nix profile install nixpkgs#infisical`. PostgreSQL and Redis can come from `services.postgresql` and `services.redis.servers` instead of containers.\n\nAn example, all three CLI steps on a machine whose CA is in `/var/lib/localhost-ca`: `nix profile install nixpkgs#infisical`, `export SSL_CERT_FILE=/var/lib/localhost-ca/ca.pem`, `infisical login --domain https://localhost:8443` (with or without `/api` at the end: both reach the same server). With home-manager, `home.sessionVariables` keeps the variable for every terminal."),
        ("Windows", "The server runs in Docker Desktop with the same compose file, or inside WSL as on Ubuntu. The CLI: `winget install infisical`, or `scoop bucket add org https://github.com/Infisical/scoop-infisical.git` then `scoop install infisical`, or npm. It logs in to a self-hosted server the same way."),
        ("macOS", "The server in Docker Desktop. The CLI: `brew install infisical/get-cli/infisical`."),
    ],
}, SecApp {
    slug: "nuclei",
    title: "Nuclei",
    summary: "A fast scanner that checks a web app, API or server against thousands of known holes, each described in a small template.",
    info: "Nuclei (MIT, from ProjectDiscovery) sends requests to a target and checks the answers against templates - YAML files that each describe one known vulnerability, misconfiguration or exposed file. The community keeps thousands of them in nuclei-templates. One Go program, no container or AI model needed.",
    url: "https://github.com/projectdiscovery/nuclei",
    install_summary: "Where to get the program and its templates, where it keeps them, and how to scan your own app - per distribution and on Windows.",
    install: &[
        ("What you get", "One program, `nuclei`, written in Go: a single file with nothing else to install. What it checks comes from templates, YAML files that each describe one known problem - a CVE, a default password, an exposed `.git` folder, a missing security header - with the request to send and what in the answer proves it. The community templates live in their own repository, nuclei-templates, and Nuclei downloads them itself on the first run. You can write templates of your own in the same format.\n\nNuclei does not prove a hole by exploiting it, as Strix does: it recognises known ones, quickly and in bulk. The project warns it is in active development, with breaking changes between releases."),
        ("Only what you may test", "A scan sends thousands of requests that look like an attack, and against someone else's server that can break the law and their terms. Scan your own machines and apps, or targets you have written permission for. ProjectDiscovery keeps `scanme.sh` addresses for trying it out. A scan of `localhost` stays on your own machine."),
        ("Every Linux distribution", "Four ways to get it. A ready binary: download the zip for your processor from github.com/projectdiscovery/nuclei/releases, unpack it, and put `nuclei` in a folder on your PATH, such as `~/.local/bin`. With Go (the README asks for Go 1.27.5 or newer): `go install -v github.com/projectdiscovery/nuclei/v3/cmd/nuclei@latest`, which puts it in `~/go/bin`. In a container: `docker run --rm projectdiscovery/nuclei -u https://example.com` (Podman takes the same command). Or Homebrew on Linux: `brew install nuclei`.\n\n`nuclei -up` updates a binary or Go install to the newest release; a package from your distribution is updated by the package manager instead."),
        ("Debian and Ubuntu", "Kali Linux, which is built on Debian, has `sudo apt install nuclei`. On Debian and Ubuntu themselves use the binary or `go install` as above; the `golang` package of older releases may be too old for it, so the binary is the simpler way."),
        ("Fedora and RHEL", "No package in the standard repositories: use the binary, `go install` with Go from `sudo dnf install golang` if it is new enough, or the container with Podman, which Fedora and RHEL already have."),
        ("Arch", "`sudo pacman -S nuclei`; the templates are downloaded on the first run, as everywhere."),
        ("openSUSE", "Look for it with `zypper search nuclei` (Tumbleweed has had it); otherwise the binary or `go install` as above."),
        ("NixOS", "`nix shell nixpkgs#nuclei` to try it, or `environment.systemPackages = [ pkgs.nuclei ];` (or `home.packages` in Home Manager) to keep it; nixpkgs has 3.11.1. `nuclei -up` cannot replace a program in the Nix store: a newer version comes with a newer nixpkgs. The templates are not in the store but in your home folder, so they update as on other systems; nixpkgs also has them as `nuclei-templates`, a fixed set to pass with `-t`."),
        ("Where it keeps things", "The templates go to `~/.local/share/nuclei/nuclei-templates` (`$XDG_DATA_HOME`). Nuclei checks for a newer template release every time it starts and downloads it; `-duc` skips that check, `nuclei -ut` updates by hand. Settings go in `~/.config/nuclei/config.yaml` - any option written as `name: value` - and for every user in `/etc/nuclei/config.yaml`. A ProjectDiscovery key, if you add one, is kept in `~/.pdcp/credentials.yaml`."),
        ("Running it", "`nuclei -u http://localhost:3400` scans one target with the default templates; `-l urls.txt` takes a list, one per line. `-as` first recognises the software on the site and runs only the templates for it - the usual first scan. Narrow it with `-t http/cves/` (a template folder), `-tags cve,exposure` or `-severity critical,high`; `-tl` lists the templates a filter selects without scanning.\n\nOutput: findings on the screen, `-o results.txt` to a file, `-j -o results.jsonl` as one JSON object per line, `-silent` for findings only. `-rl` limits the requests per second (150 by default) - lower it for a small server. Fuzzing templates, which change parameters to look for new holes, run only with `-dast`, and templates that run code only with `-code`."),
        ("The cloud and AI parts", "All of the above runs locally, with no account. ProjectDiscovery's cloud is optional: `nuclei -auth`, or the setting `PDCP_API_KEY`, adds a free key, and `-dashboard` then uploads a scan's results to its web dashboard. `-ai \"find admin login pages\"` has its cloud write and run a template from a sentence: it needs that key, sends the prompt to ProjectDiscovery, and is limited to 100 a day. Leave both out to keep everything on your own machine."),
        ("Windows", "Download the Windows zip from the releases page, unpack `nuclei.exe` into a folder and add that folder to PATH (Settings, System, About, Advanced system settings, Environment Variables), or run it from that folder in PowerShell. `go install` works the same with Go for Windows, putting it in `%USERPROFILE%\\go\\bin`, and Docker Desktop runs the container. The templates and settings go to folders under your user folder, `nuclei -version` shows which. Microsoft Defender sometimes flags security scanners: check the download against the checksums on the releases page before allowing it."),
        ("macOS", "`brew install nuclei`, or the macOS zip from the releases page (Intel or Apple Silicon)."),
    ],
}, SecApp {
    slug: "netbird",
    title: "NetBird",
    summary: "A WireGuard mesh VPN: your machines reach each other directly, wherever they are, with access rules in one dashboard.",
    info: "NetBird (client BSD-3-Clause; management, signal and relay AGPL-3.0) connects computers, servers and phones into one private network over WireGuard, peer to peer through NAT and firewalls, with a relay as fallback. Access policies, users and setup keys live in a web dashboard, on NetBird's cloud or on a coordination server you run yourself. An open-source alternative to Tailscale.",
    url: "https://github.com/netbirdio/netbird",
    install_summary: "The client per system, connecting a machine, and running your own coordination server.",
    install: &[
        ("What you get", "A private network between your own machines, wherever they are: each gets an address in NetBird's range (100.x.y.z) on a WireGuard interface, `wt0`, and reaches the others directly, peer to peer, through firewalls and home routers, falling back to a relay when a direct path fails. Who may reach what is set by access policies in one web dashboard; people log in with an identity provider, servers join with a setup key. Similar to Tailscale, but every part is open source and can be self-hosted. Version v0.86.1 (December 2026)."),
        ("The two halves", "The client runs on every machine: a root service that creates the `wt0` interface, routes and firewall rules (iptables or nftables on Linux, rules named Netbird on Windows) and a small DNS resolver for peer names, plus the `netbird` command and an optional desktop app, `netbird-ui`. The client is BSD-3-Clause.\n\nThe coordination server - management, signal, relay with STUN, and the dashboard - tells peers about each other; the traffic itself goes between the peers. Use NetBird's cloud (`https://api.netbird.io`, free for a few users) or run it yourself; those server parts are AGPL-3.0."),
        ("Connecting a machine, on every system", "`sudo netbird up` opens a browser to log in (without `sudo` when the desktop app runs the service). A server without a browser joins with a key made in the dashboard: `sudo netbird up --setup-key <KEY>`. For your own coordination server add `--management-url https://netbird.example.com` (or `sudo NB_MANAGEMENT_URL=... NB_SETUP_KEY=... netbird up` - a plain `export` does not pass through `sudo`).\n\n`netbird status` shows the connection, `netbird status -d` every peer and whether it is reached directly or relayed; `ip addr show wt0` the address. `netbird down` disconnects. The client needs no open inbound port: only outbound TCP 443 and UDP 3478 and 443."),
        ("Every Linux distribution", "The install script: `curl -fsSL https://pkgs.netbird.io/install.sh | sh` - read it first, since it runs as root and adds a package repository. Updating: `netbird down`, download the script, `./install.sh --update`, `netbird up`. Or in a container: `docker run --rm -d --name peer1 --hostname peer1 --cap-add=NET_ADMIN --cap-add=SYS_ADMIN --cap-add=SYS_RESOURCE -e NB_SETUP_KEY=<KEY> -v netbird-client:/var/lib/netbird netbirdio/netbird:latest`.\n\nThe desktop app needs GTK 4.10 or newer and WebKitGTK 6.0, which its package does not pull in by itself; on GNOME its tray icon needs the AppIndicator extension. With UFW or firewalld, `sudo ufw allow in on wt0` (or the firewalld equivalent) may be needed."),
        ("Debian and Ubuntu", "Add NetBird's repository: `sudo apt-get install ca-certificates curl gnupg -y`, then `curl -sSL https://pkgs.netbird.io/debian/public.key | sudo gpg --dearmor --output /usr/share/keyrings/netbird-archive-keyring.gpg` and `echo 'deb [signed-by=/usr/share/keyrings/netbird-archive-keyring.gpg] https://pkgs.netbird.io/debian stable main' | sudo tee /etc/apt/sources.list.d/netbird.list`. Then `sudo apt-get update && sudo apt-get install netbird`. The desktop app (Ubuntu 24.04+, Debian 13+): `sudo apt-get install netbird-ui libgtk-4-1 libwebkitgtk-6.0-4 xdg-utils`."),
        ("Fedora and RHEL", "Write `/etc/yum.repos.d/netbird.repo` with `baseurl=https://pkgs.netbird.io/yum/`, `gpgkey=https://pkgs.netbird.io/yum/repodata/repomd.xml.key` and `gpgcheck=1`, `repo_gpgcheck=1`; register it with `sudo dnf config-manager addrepo --from-repofile=/etc/yum.repos.d/netbird.repo` (Fedora 41 and later; `--add-repo` on older DNF). Then `sudo dnf install netbird`. The desktop app (Fedora 43+, RHEL 10+ with EPEL): `sudo dnf install netbird-ui gtk4 webkitgtk6.0 xdg-utils`. RHEL 9: `sudo yum install netbird`, without the desktop app."),
        ("Arch", "Not in the official repositories: the AUR has `netbird` (built from source), `netbird-bin` and `netbird-ui-bin` - `git clone https://aur.archlinux.org/netbird-bin.git`, `cd netbird-bin`, `makepkg -si`. Then `sudo systemctl enable --now netbird@main.service` (note the instance name `@main`)."),
        ("openSUSE", "`sudo zypper addrepo https://pkgs.netbird.io/yum/ netbird`, then `sudo zypper in netbird` (Tumbleweed and Leap); check the key fingerprint `AA9C 09AA 9DEA 2F58 112B 40DF DFFE AB2F D267 A61F` when zypper asks. MicroOS: `transactional-update pkg in netbird` and reboot."),
        ("NixOS", "`services.netbird.enable = true;` in the configuration, and `pkgs.netbird-ui` in `environment.systemPackages` for the desktop app, then `sudo nixos-rebuild switch`. NixOS 26.05 carries 0.71.4, behind the v0.86.1 release; a client that old may lack features a new server offers."),
        ("Running your own server", "It needs a Linux machine with a public IP address and a domain name pointing at it, at least 1 CPU and 2 GB of RAM, Docker with Compose 2, `jq` and `curl`. Public TCP 443 and UDP 3478 must reach it, and port 80 must be free on it. Then `export NETBIRD_DOMAIN=netbird.example.com` and `curl -fsSL https://github.com/netbirdio/netbird/releases/latest/download/getting-started.sh | bash` - again, read the script first. It writes a `docker-compose.yml` with management, signal, relay and STUN, the dashboard and Traefik (which gets a Let's Encrypt certificate itself), with Dex as the built-in user store, and starts them. No users exist yet: the first administrator is created at `https://netbird.example.com/setup`.\n\nA coordination server on a laptop behind a home router is of little use: the other machines must reach it from outside. A small rented server, or NetBird's cloud, is the usual place."),
        ("Windows", "The installer from `https://pkgs.netbird.io/windows/x64` (EXE) or `https://pkgs.netbird.io/windows/msi/x64` (MSI) puts the app in `C:\\Program Files\\NetBird` and adds the service; silently with `/S` (EXE) or `msiexec /i ... /quiet` (MSI). `netsh interface ip show config name=\\\"wt0\\\"` shows the address."),
        ("macOS", "The same install script installs app and service; or the `.pkg` from `https://pkgs.netbird.io/macos/arm64` (Apple Silicon) or `/amd64` (Intel); or `brew install netbirdio/tap/netbird`, `sudo netbird service install`, `sudo netbird service start`, and `brew install --cask netbirdio/tap/netbird-ui` for the app. The interface is called `utun100` there."),
    ],
}, SecApp {
    slug: "trufflehog",
    title: "TruffleHog",
    summary: "Finds leaked passwords, API keys and tokens in git history, folders, buckets and images - and checks which still work.",
    info: "TruffleHog (AGPL-3.0) scans code repositories with their whole history, GitHub and GitLab, file systems, S3 and GCS buckets, Docker images and more for over 800 kinds of credentials, then verifies each by trying it against the provider's API, so you know which are live. Used by hand, in CI as a gate, and as a pre-commit hook.",
    url: "https://github.com/trufflesecurity/trufflehog",
    install_summary: "Getting it per system, what verification sends where, scanning, and using it as a gate in CI.",
    install: &[
        ("What you get", "One program that searches for leaked credentials - API keys, passwords, tokens, private keys - in git history, GitHub and GitLab organisations, folders, S3 and GCS buckets, Docker images and more, recognising over 800 kinds. Then it checks each one: a verified result means TruffleHog logged in with it or called the provider's API and it worked, so the secret is live, not an example or an old revoked key. Version v3.101.0 (December 2026); AGPL-3.0."),
        ("Verification sends the secret out", "To verify, TruffleHog sends each found credential to its provider - the AWS detector, for example, calls `GetCallerIdentity` with the key it found. That is the point of it, but it means a secret from a private repository travels over the network to that provider, and the attempt can show up in the owner's logs. Scan code you are responsible for. `--no-verification` keeps everything on your machine, at the price of not knowing which hits are live. `analyze` goes further and sends more requests to find out what a key may do."),
        ("Scanning", "A repository's whole history: `trufflehog git https://github.com/trufflesecurity/test_keys --results=verified` (that repository holds test keys on purpose), or a local one with `trufflehog git file://. --results=verified,unknown`. A GitHub organisation: `trufflehog github --org=myorg --results=verified`; a repository with its issue and pull-request comments: `trufflehog github --repo=https://github.com/me/repo --issue-comments --pr-comments`. Files and folders: `trufflehog filesystem path/to/dir`. A Docker image: `trufflehog docker --image name:tag`, or `docker://` for a local one, `file://image.tar` for a saved one. A bucket: `trufflehog s3 --bucket=<name>`. Anything else through `trufflehog stdin`.\n\n`--results=` picks what to show: `verified`, `unknown` (verification failed on a network or API error), `unverified`, or several joined by commas; the default shows all three. `--json` gives one JSON object per finding, `--sarif` the format code-scanning tools read. A line with a `trufflehog:ignore` comment is skipped."),
        ("As a gate in CI and before commits", "`--fail` exits with 183 when anything is found, `--fail-on-scan-errors` with 1 when part of the scan failed (otherwise both end in 0) - use both in a gate. Checking only what a branch adds: `trufflehog git file://. --since-commit main --branch feature-1 --results=verified,unknown --fail`. In GitHub Actions, `uses: trufflesecurity/trufflehog@main` with `fetch-depth: 0` on the checkout and `extra_args: --results=verified,unknown`. A pre-commit hook is described in the project's PreCommit.md. Custom patterns go in a YAML file passed with `--config=`: a regular expression and keywords per detector, optionally a webhook that verifies a match."),
        ("Every Linux distribution", "The install script puts one program in a folder: `curl -sSfL https://raw.githubusercontent.com/trufflesecurity/trufflehog/main/scripts/install.sh | sh -s -- -b /usr/local/bin` (with `sudo` for that folder, or `-b ~/.local/bin` without); add `-v` to check the release signature with cosign, and a tag such as `v3.101.0` at the end to pin a version. Read the script first. Or unpack a release from GitHub - the checksums file is signed, and `cosign verify-blob` plus `sha256sum --ignore-missing -c` check it. Or in Docker, nothing installed: `docker run --rm -it -v \"$PWD:/pwd\" trufflesecurity/trufflehog:latest filesystem /pwd`. Or from source with Go: `git clone https://github.com/trufflesecurity/trufflehog.git`, `cd trufflehog`, `go install`."),
        ("Debian and Ubuntu", "Debian has a package only in unstable (sid), at 3.60.0 - far behind; use the install script or a release instead."),
        ("Fedora, RHEL, Arch and openSUSE", "No package in their own repositories (Arch's AUR may have one): use the install script, a release, or Docker."),
        ("NixOS", "`nix profile install nixpkgs#trufflehog`, `environment.systemPackages` or home-manager's `home.packages` - 3.95.3 in nixpkgs, a few releases behind 3.101.0. To try it without installing: `nix shell nixpkgs#trufflehog -c trufflehog --version`."),
        ("Windows", "The project documents Docker: in PowerShell `docker run --rm -it -v \"${PWD}:/pwd\" trufflesecurity/trufflehog filesystem /pwd`, in the Command Prompt with `%cd:/=\\\\%` for the folder. The GitHub releases also carry a Windows program to unpack, or run the Linux version inside WSL."),
        ("macOS", "`brew install trufflehog`. On Apple Silicon in Docker add `--platform linux/arm64`."),
    ],
}, SecApp {
    slug: "authentik",
    title: "authentik",
    summary: "Your own identity provider: one login and two-factor for all your apps, over OAuth2/OpenID Connect, SAML, LDAP, RADIUS or a proxy in front.",
    info: "authentik (MIT, with an enterprise part under its own license) is a self-hosted identity provider for single sign-on: users log in once, with a password, passkey or second factor, and apps accept that login over OAuth2/OIDC, SAML, LDAP or RADIUS; apps without login support get one through its proxy. It runs in containers with PostgreSQL.",
    url: "https://github.com/goauthentik/authentik",
    install_summary: "What it needs, the Docker Compose install and first login, HTTPS, outposts, upgrades and backups - per distribution and on Windows.",
    install: &[
        ("What you get", "A server where your users and groups live, with a web interface for them and for you. Apps hand their login to it: a web app over OAuth2/OpenID Connect or SAML (Nextcloud, Grafana, GitLab, Proxmox), an older program over LDAP, a VPN or Wi-Fi access point over RADIUS. An app with no login of its own gets one from authentik's proxy, which sits in front of it. What a login asks for - password, passkey, a code from an app, a link by email - is set in flows you put together yourself.\n\nThe main code is MIT; the folder `authentik/enterprise` is under authentik's own enterprise license, for features in its paid plan."),
        ("What it needs", "At least 2 processor cores and 2 GB of memory, a container engine - Docker with Compose v2, or Podman - and PostgreSQL 14 to 18, which the Compose file brings along. Current versions keep their cache, sessions and background tasks in PostgreSQL; older ones also needed Redis, so an old guide may mention it. Inside, it always works in UTC: do not mount `/etc/localtime` into its containers."),
        ("With Docker Compose, on every system", "In an empty folder: `curl -O https://docs.goauthentik.io/compose.yml`, then two secrets into the `.env` file next to it:\n\n`echo \"PG_PASS=$(openssl rand -base64 36 | tr -d '\\n')\" >> .env`\n\n`echo \"AUTHENTIK_SECRET_KEY=$(openssl rand -base64 60 | tr -d '\\n')\" >> .env`\n\nThen `docker compose pull` and `docker compose up -d`. It listens on port 9000 (http) and 9443 (https, with a certificate it makes itself); `COMPOSE_PORT_HTTP=80` and `COMPOSE_PORT_HTTPS=443` in `.env` move them. Keep `.env` private and backed up: without `AUTHENTIK_SECRET_KEY` every session is lost, and without `PG_PASS` the database will not open."),
        ("The first login", "Open `http://your-server:9000/if/flow/initial-setup/` - with the slash at the end - and choose a password and email address for the first administrator, `akadmin`. The first page asks for it by itself on a fresh install. Then log in, open the Admin interface, and make an account of your own with a second factor; keep `akadmin` for emergencies."),
        ("Settings", "Every setting is a variable in `.env` starting with `AUTHENTIK_`, double underscores for the levels: `AUTHENTIK_EMAIL__HOST`, `__PORT` (25, or 587 with `AUTHENTIK_EMAIL__USE_TLS=true`, 465 with `__USE_SSL=true`, never both), `__USERNAME`, `__PASSWORD` and `__FROM` for email, which password resets and invitations need. After a change `docker compose up -d` again. `docker compose exec worker ak test_email you@example.com` sends a test mail; `docker compose run --rm worker ak dump_config` shows every setting in effect."),
        ("HTTPS and a reverse proxy", "In front of authentik, a reverse proxy (Caddy, nginx, Traefik) with a real certificate does the HTTPS, passing to port 9443 or 9000. It must pass `X-Forwarded-Proto`, `X-Forwarded-For` and the host, and allow WebSockets (`Upgrade` and `Connection` headers), which the outposts use. authentik only believes those headers from trusted addresses - by default localhost and the private ranges, set with `AUTHENTIK_LISTEN__TRUSTED_PROXY_CIDRS`. If pages load as http or spin forever, one of these is missing. For Caddy one line does it: `auth.example.com { reverse_proxy localhost:9000 }`."),
        ("Outposts", "Parts that run beside the server, each for one way in: the LDAP outpost (ports 3389, and 6636 for LDAPS), the RADIUS outpost (1812) and the proxy outpost, which logs users in before passing them on to an app. The Compose worker can start them itself, since it has the Docker socket mounted - which also gives it power over all your containers, so the docs suggest a socket proxy or removing that mount and starting outposts by hand. Server and outposts must always be the same version."),
        ("Upgrade and back up", "Everything that matters is in PostgreSQL. Back it up before every upgrade and regularly: `docker compose exec postgresql pg_dump -U authentik authentik > authentik.sql`, kept off the machine, with `.env`, and the `/data`, `/certs`, `/custom-templates` and `/blueprints` folders if you use them. Upgrading: download `compose.yml` again, `docker compose pull`, `docker compose up -d`; the database is migrated at start. Never go back to an older version, and do not skip a major version: go through the last release of each in turn."),
        ("Debian and Ubuntu", "Docker from Docker's own repository (docs.docker.com) brings `docker compose`; the distribution's `docker.io` with `docker-compose-v2` (Ubuntu) works too. `sudo usermod -aG docker $USER`, log out and in, then the Compose steps above."),
        ("Fedora and RHEL", "Podman is already there: `sudo dnf install podman-compose`, then the same steps with `podman compose` in place of `docker compose`. For the outposts' automatic start, switch on Podman's Docker-compatible socket with `systemctl --user enable --now podman.socket`."),
        ("Arch", "`sudo pacman -S docker docker-compose`, `sudo systemctl enable --now docker`, add yourself to the `docker` group, then the Compose steps."),
        ("openSUSE", "`sudo zypper install docker docker-compose`, `sudo systemctl enable --now docker`, add yourself to the `docker` group, then the Compose steps."),
        ("NixOS", "The Compose file works with `virtualisation.docker.enable = true;`, or `virtualisation.podman.enable = true;` with `podman-compose`. nixpkgs also packages authentik itself, without containers - `authentik` and the outposts `authentik-outposts.ldap`, `.proxy` and `.radius`, at 2025.12.6, behind the current release - but NixOS has no `services.authentik` module of its own. The nix-community flake authentik-nix adds one that runs it with a local PostgreSQL."),
        ("Windows", "Docker Desktop (with WSL 2) runs the Compose file: run the steps in a WSL terminal, where `openssl` and `curl` are at hand, or write `.env` by hand with two long random strings. Then the server is at `http://localhost:9000`. For a server others rely on, a Linux machine or virtual machine is the usual place; Windows apps and Active Directory can still log in through it."),
        ("macOS", "Docker Desktop, OrbStack or Podman Desktop runs the Compose file with the same commands."),
    ],
}, SecApp {
    slug: "semgrep",
    title: "Semgrep",
    summary: "Searches code by its structure for security bugs and broken coding rules, with ready rule sets and rules you write like code.",
    info: "Semgrep Community Edition (LGPL-2.1) is a static analyser for more than 30 languages: rules are patterns that look like the code they find, matched on the program's structure rather than its text. It runs locally, from the command line, in CI or before commits; Semgrep's paid platform adds cross-file analysis, Pro rules and a dashboard.",
    url: "https://github.com/semgrep/semgrep",
    install_summary: "Getting it per system, scanning with ready or own rules, what it sends, and using it as a gate.",
    install: &[
        ("What you get", "A static analyser for more than 30 languages that searches code by its structure, not its text: the pattern `$X == $X` finds `x == x` and `a.b == a.b` but not `x == y`, whatever the spacing. Thousands of ready rules find security bugs (injections, weak crypto, unsafe deserialisation) and enforce coding rules, and your own rules look like the code they look for. It runs locally; by default your code is never uploaded. Version 1.190.0 (December 2026)."),
        ("Licenses", "The engine, Semgrep Community Edition, is LGPL-2.1. The rules Semgrep maintains are under the Semgrep Rules License: free for your own use, internally in a company too, but not to build into a competing product or service. Rules from others in the registry keep their own license (Trail of Bits' are AGPL-3.0). Cross-file analysis, the Pro rules, secrets and dependency scanning are part of Semgrep's paid platform."),
        ("Scanning", "`semgrep scan --config auto` picks rules for the languages it finds - and, to do that, logs in to the Semgrep Registry with your project's URL. A named ruleset instead: `semgrep scan --config p/default`, or a narrower one such as `p/python-command-injection`, `p/secrets`, `p/owasp-top-ten`. Your own rule file or folder: `--config myrules/`. A quick pattern without a file: `semgrep scan -e '$X == $X' --lang=py src/`.\n\n`--json` and `--sarif` give machine-readable output (`--sarif-output=file.sarif` writes a copy). `--error` makes it exit with 1 when anything is found, for scripts and CI; without it, findings still end in 0. Other exit codes say what failed: 2 a fatal error, 4 an invalid pattern, 5 a rule file that is not valid YAML, 7 no configuration."),
        ("What it sends", "Rules fetched from the registry (`--config auto`, `p/...`) report pseudonymous metrics about the rules to semgrep.dev, and `--config auto` sends the project URL. `--metrics=off` (or `SEMGREP_SEND_METRICS=off`) stops metrics; with only local rule files and no login, nothing is sent. `--disable-version-check` stops the check for new versions. `semgrep login` is optional: it unlocks the Pro rules and the Pro engine (`--pro`, cross-file analysis, Apex, C# and Elixir) and `semgrep ci`, which runs the rules set up on the platform and sends findings to its dashboard."),
        ("Writing a rule", "A YAML file: `rules:`, then per rule an `id`, `languages` (such as `[python]`), a `message`, a `severity` (`LOW`, `MEDIUM`, `HIGH`, `CRITICAL`) and a `pattern` - for example `pattern: hashlib.md5(...)` with the message Found md5 usage. `...` matches any arguments, `$X` any expression and binds it, so `$X == $X` needs both sides to be the same. `patterns`, `pattern-either` and `pattern-not` combine several; `pattern-regex` falls back to text. Test it with `semgrep scan --config my-rule.yaml path/to/code`."),
        ("In CI and before commits", "The simplest gate is `semgrep scan --config p/default --error --metrics=off` in any CI job, or the Docker image `semgrep/semgrep`. Semgrep's own way is `semgrep ci` with a `SEMGREP_APP_TOKEN` from its platform, which reports only what a pull request adds and fails on findings by default. A pre-commit hook is documented on its pre-commit page."),
        ("Every Linux distribution", "Python 3.10 or newer: `pipx install semgrep` or `uv tool install semgrep` (the project's preferred ways), or `python3 -m pip install semgrep`; `semgrep --version` checks it. Upgrading: `pipx upgrade semgrep`. Without installing: `docker run --rm -v \"${PWD}:/src\" semgrep/semgrep semgrep scan --config p/default`."),
        ("Debian, Ubuntu, Fedora, RHEL, Arch and openSUSE", "None of them packages Semgrep in its own repositories: use pipx, uv or Docker. On Debian and Ubuntu `sudo apt install pipx` first, on Fedora `sudo dnf install pipx`, on Arch `sudo pacman -S python-pipx`."),
        ("NixOS", "`nix profile install nixpkgs#semgrep`, `environment.systemPackages` or home-manager's `home.packages` - 1.161.0 in nixpkgs, behind 1.190.0, so it prints that a new version is available; `--disable-version-check` silences that. To try it without installing: `nix shell nixpkgs#semgrep -c semgrep scan --metrics=off -e '$X == $X' --lang=py .`"),
        ("Windows", "Native Windows is in beta: install Python (tick Add python.exe to PATH), set `PYTHONUTF8=1` for your user - in PowerShell `[System.Environment]::SetEnvironmentVariable('PYTHONUTF8', '1', 'User')` - then `pipx install semgrep` or `uv tool install semgrep`. Inside WSL it installs as on Ubuntu; Docker Desktop runs the image."),
        ("macOS", "`brew install semgrep` (often behind) or pipx/uv. Apple Silicon only, with an arm64 Python: Intel Macs are supported up to 1.182 and need the Docker image after that."),
    ],
}, SecApp {
    slug: "wazuh",
    title: "Wazuh",
    summary: "Security monitoring for many machines: agents watch files, logs, vulnerabilities and configuration, a central server alerts and reacts.",
    info: "Wazuh (GPLv2, its engine AGPL-3.0) is an open-source SIEM and XDR grown out of OSSEC: a light agent on each Linux, Windows or macOS machine reports file changes, logs, vulnerable software and configuration problems to a central manager, which analyses them by rules, raises alerts, can respond, and shows it all in a web dashboard backed by a search index. The central part needs about 8 GB of RAM.",
    url: "https://github.com/wazuh/wazuh",
    install_summary: "The central server all-in-one or in Docker, what it needs, and installing agents per system.",
    install: &[
        ("What you get", "A security monitoring system for many machines at once - a SIEM and XDR in the trade's words. An agent on each computer watches it: changes to important files (file integrity monitoring), its logs, installed software checked against known vulnerabilities (CVEs), its configuration against benchmarks (security configuration assessment), signs of malware and rootkits. A central server analyses what the agents send, raises alerts by its rules, can react (active response: block an address, stop a process) and shows everything in a web dashboard, also for compliance reports (PCI DSS, HIPAA, GDPR). It grew out of OSSEC. Version 5.0.0 (December 2026)."),
        ("The parts", "Agent: runs on every monitored machine - Linux, Windows, macOS. Manager (server): receives and analyses the agents' data with the Wazuh Engine, its rule engine since 5.0. Indexer: a search engine (based on OpenSearch) that stores alerts and events. Dashboard: the web interface on port 443. The central three can share one machine (all-in-one) or be spread out. Agents connect to the manager on TCP 1517 since 5.0 - over HTTPS, enrolling with a token; older 4.x agents used 1514 and 1515.\n\nLicense: GPLv2, except the engine (AGPL-3.0) and a few shared libraries that may be used under either."),
        ("What it needs", "The central part is heavy. All-in-one for up to 25 agents: 4 vCPU, 8 GB RAM, 120 GB disk (90 days of data); 26-100 agents: 8 vCPU and 16 GB RAM. Supported systems for it: Ubuntu 24.04 and 26.04 LTS, RHEL 9 and 10, Amazon Linux 2023, 64-bit x86 or Arm. Docker single-node: at least 4 cores, 8 GB RAM, 50 GB. A desktop or laptop that is also used for other work is not a good place for it; a separate small server or virtual machine is. The agent itself is light."),
        ("Central part: quick install", "On a supported Ubuntu or RHEL machine: `curl -sO https://packages.wazuh.com/production/5.x/installation-assistant/wazuh-install-5.0.0.sh && sudo bash ./wazuh-install-5.0.0.sh -a -id` installs manager, indexer and dashboard together; add `-as <address>` when agents reach it by a name or public address. Read the script before running it as root. At the end it prints the `admin` user's password - store it in your password manager. The dashboard is then at `https://<address>`; the browser warns, since Wazuh made its own certificate authority. Open TCP 443 to those who use the dashboard and TCP 1517 to the agents."),
        ("Central part: Docker", "`git clone https://github.com/wazuh/wazuh-docker.git -b v5.0.0`, `cd wazuh-docker/single-node/`, then `curl -fsS -o wazuh-certs-tool.sh https://packages.wazuh.com/production/5.x/installation-assistant/wazuh-certs-tool-5.0.0.sh`, the certificates with `bash ../tools/utils/deployment/certificates-conf.sh --cert --copy --priv --agent-san <DOCKER_HOST_IP>` (the address agents will use), and once, before the first start, the passwords with `bash ../tools/utils/deployment/credentials-conf.sh` - the images ship none. Then `docker compose up -d`; it is ready when `docker compose ps` shows three containers healthy. The dashboard is at `https://<DOCKER_HOST_IP>`; the admin password: `grep '^WAZUH_INDEXER_ADMIN_PASSWORD=' config/credentials/indexer.env | cut -d= -f2-`.\n\nThe host needs `vm.max_map_count` of at least 262144 (the kernel's default is 65530), or the indexer fails: `sudo sysctl -w vm.max_map_count=262144`, and to keep it `echo \"vm.max_map_count=262144\" | sudo tee /etc/sysctl.d/99-wazuh-max-map-count.conf` then `sudo sysctl --system`. On NixOS: `boot.kernel.sysctl.\"vm.max_map_count\" = 262144;`."),
        ("Adding an agent", "Create an enrollment token in the dashboard, under Agents management, Enrollment tokens - or on a Docker setup with `docker compose exec wazuh.manager /var/wazuh-manager/bin/wazuh-manager-authd --create-enrollment-token --address <DOCKER_HOST_IP> --max-uses 1 --ttl 1h` (one use, valid an hour). Install the agent with that token and a name (without one, the host name is used); it enrolls over TCP 1517 and appears in the dashboard. `grep ^status /var/ossec/var/run/wazuh-agentd.state` on Linux shows whether it is connected, and `grep 'Token bootstrap: enrollment succeeded' /var/ossec/logs/ossec.log` whether enrolling worked.\n\nWazuh 5 replaced the `WAZUH_MANAGER` setting of 4.x guides with `WAZUH_ENROLLMENT_TOKEN`, so 4.x install commands from older tutorials do not apply; agents still on 4.x have their own procedure in the docs (Enrolling Wazuh 4.x agents). An agent works with a manager of the same version or newer, never older: after installing, stop the package manager from upgrading the agent past the manager - the system sections show how.\n\nWith `sudo`, put the variables after it (`sudo WAZUH_ENROLLMENT_TOKEN=... apt-get install ...`): `sudo` does not pass on variables set before it."),
        ("Debian and Ubuntu", "As root, add Wazuh's repository: `apt-get update && apt-get install -y gnupg apt-transport-https curl`, then `curl -fsS https://packages.wazuh.com/key/GPG-KEY-WAZUH | gpg --no-default-keyring --keyring gnupg-ring:/usr/share/keyrings/wazuh.gpg --import && chmod 644 /usr/share/keyrings/wazuh.gpg`, then `echo \"deb [signed-by=/usr/share/keyrings/wazuh.gpg] https://packages.wazuh.com/production/5.x/apt/ stable main\" | tee /etc/apt/sources.list.d/wazuh.list && apt-get update`. Install: `WAZUH_ENROLLMENT_TOKEN='<ENROLLMENT_TOKEN>' WAZUH_AGENT_NAME='<AGENT_NAME>' apt-get install -y wazuh-agent`, then `systemctl daemon-reload`, `systemctl enable wazuh-agent`, `systemctl start wazuh-agent`.\n\nTo keep it from overtaking the manager: comment out the repository (`sed -i \"s/^deb /#deb /\" /etc/apt/sources.list.d/wazuh.list && apt-get update`) or hold the package (`echo \"wazuh-agent hold\" | dpkg --set-selections`; `apt-mark unhold wazuh-agent` before upgrading it on purpose)."),
        ("Fedora and RHEL", "As root: `rpm --import https://packages.wazuh.com/key/GPG-KEY-WAZUH && echo -e '[wazuh]\\ngpgcheck=1\\ngpgkey=https://packages.wazuh.com/key/GPG-KEY-WAZUH\\nenabled=1\\nname=EL-$releasever - Wazuh\\nbaseurl=https://packages.wazuh.com/production/5.x/yum/\\npriority=1' | tee /etc/yum.repos.d/wazuh.repo`. Install: `WAZUH_ENROLLMENT_TOKEN='<ENROLLMENT_TOKEN>' WAZUH_AGENT_NAME='<AGENT_NAME>' dnf install -y wazuh-agent`, then `systemctl daemon-reload`, `systemctl enable wazuh-agent`, `systemctl start wazuh-agent`. Afterwards `sed -i \"s/^enabled=1/enabled=0/\" /etc/yum.repos.d/wazuh.repo` keeps it from overtaking the manager."),
        ("Arch and openSUSE", "openSUSE has its own instructions: as root `rpm --import https://packages.wazuh.com/key/GPG-KEY-WAZUH`, a file `/etc/zypp/repos.d/wazuh.repo` with `[wazuh]`, `gpgcheck=1`, `gpgkey=https://packages.wazuh.com/key/GPG-KEY-WAZUH`, `enabled=1`, `name=Wazuh repository`, `baseurl=https://packages.wazuh.com/production/5.x/yum/`, then `zypper refresh` and `WAZUH_ENROLLMENT_TOKEN='<ENROLLMENT_TOKEN>' WAZUH_AGENT_NAME='<AGENT_NAME>' zypper install -y wazuh-agent`; afterwards `sed -i \"s/^enabled=1/enabled=0/\" /etc/zypp/repos.d/wazuh.repo`. Arch: no package in the official repositories; the AUR may have one. Neither is a supported system for the central part."),
        ("NixOS", "Neither the agent nor the server is in nixpkgs, and NixOS has no Wazuh module (checked in NixOS 26.05). Both run in containers. The central part with the Docker steps above, with `vm.max_map_count` set in the configuration. The agent from the same repository: `cd wazuh-docker/wazuh-agent`, put the token into its `docker-compose.yml` (`WAZUH_ENROLLMENT_TOKEN=`, optionally `WAZUH_AGENT_NAME=`; image `wazuh/wazuh-agent:5.0.0`) and `docker compose up -d`. An agent in a container sees the container, not the whole machine, unless host folders and logs are mounted into it."),
        ("Windows", "The agent: download `https://packages.wazuh.com/production/5.x/windows/wazuh-agent-5.0.0.msi`, then in the Command Prompt `start /wait wazuh-agent-5.0.0.msi /q WAZUH_ENROLLMENT_TOKEN=\"<token>\" WAZUH_AGENT_NAME=\"<name>\"` (or `Start-Process` with the same arguments in PowerShell), and `NET START WazuhSvc`. The central part runs in Docker Desktop with the Docker steps."),
        ("macOS", "The agent: `curl -O https://packages.wazuh.com/production/5.x/macos/wazuh-agent-5.0.0.arm64.pkg` (or `.intel64.pkg`), `sudo installer -pkg wazuh-agent-5.0.0.arm64.pkg -target /`, enroll with `sudo /Library/Ossec/bin/wazuh-agent-auth --token-file <file with the token>`, start with `sudo launchctl bootstrap system /Library/LaunchDaemons/com.wazuh.agent.plist`. `grep ^status /Library/Ossec/var/run/wazuh-agentd.state` shows `status='connected'` when it works."),
    ],
}, SecApp {
    slug: "zap",
    title: "ZAP",
    summary: "A proxy between your browser and a web app that shows every request, lets you change it, and scans the app for vulnerabilities.",
    info: "ZAP, the Zed Attack Proxy (Apache-2.0, now 'ZAP by Checkmarx'), sits between a browser and a web app: it records every request and answer, lets you stop and change them, spiders the app, and scans it - passively by reading the traffic, actively by sending attacks. A desktop program in Java, also run without a screen in a container, in CI.",
    url: "https://github.com/zaproxy/zaproxy",
    install_summary: "The desktop program and its Java, the container with its ready-made scans, the browser certificate, and how to scan your own app - per distribution and on Windows.",
    install: &[
        ("What you get", "A desktop program with your app's pages in a tree and every request and answer in a list. As a proxy it sees all traffic between a browser and the app, and can stop a request so you change it before it goes on - a cookie, a hidden form field, a price. Spiders find the pages by themselves: the traditional one follows links, the client spider drives a real browser for apps built in JavaScript. The passive scan reads all traffic and reports problems without changing anything; the active scan sends attacks - SQL injection, cross-site scripting, path traversal - and reports what worked.\n\nMore comes as add-ons from its Marketplace, all free (Manage Add-ons on the toolbar). The newest release is 2.17.1; weekly builds come in between."),
        ("Only what you may test", "ZAP's own guide warns: actively scan only an app you have permission to test, since attacks can damage its functions and data. The passive scan and the baseline scan below only read, but they still send many requests. Your own app on `localhost` is the safe place to start."),
        ("What it needs", "Java 17 or newer for the Linux and Windows installers and the zip packages - Adoptium (adoptium.net) has it for every system, distributions as `openjdk-17-jre` or newer. The macOS installers, the Snap, the Flatpak and the containers bring their own Java. Some 250 MB of disk."),
        ("Every Linux distribution", "Its own channels, kept by the ZAP team: `sudo snap install zaproxy --classic` (run `zaproxy`), or `flatpak install flathub org.zaproxy.ZAP` (run `flatpak run org.zaproxy.ZAP`). Or from zaproxy.org/download: the Linux installer `ZAP_2_17_1_unix.sh`, or the package `ZAP_2.17.1_Linux.tar.gz` - unpack it and start `./zap.sh`. Browsers and virus scanners sometimes flag the downloads; check them against the checksums on the GitHub release."),
        ("Debian and Ubuntu", "The Snap or Flatpak above, or `sudo apt install openjdk-17-jre` and the tar.gz. Kali Linux has it as `sudo apt install zaproxy`."),
        ("Fedora and RHEL", "The Flatpak - Fedora has Flathub ready - or `sudo dnf install java-17-openjdk` (or newer) and the tar.gz."),
        ("Arch", "In the AUR as `zaproxy`, or the Flatpak, or `sudo pacman -S jre17-openjdk` and the tar.gz."),
        ("openSUSE", "The ZAP team names a package `zap` in the openSUSE Build Service, project `home:cabelo`: add that repository with `zypper addrepo`, then `sudo zypper install zap`. Or the Flatpak."),
        ("NixOS", "`nix shell nixpkgs#zap`, or `pkgs.zap` in `environment.systemPackages` or Home Manager's `home.packages`; nixpkgs has 2.17.0 with its own Java, and the program is called `zap`. The Flatpak works with `services.flatpak.enable = true;`. Add-ons are kept in your home folder, so the Marketplace works as elsewhere; ZAP's check for a newer version of itself cannot update a program in the Nix store."),
        ("The browser and its certificate", "ZAP listens as a proxy on `localhost:8080` (Tools, Options, Network to change it). The simplest start is Manual Explore on the Quick Start tab: enter your app's address and pick Firefox or Chrome, and ZAP opens that browser already set to use it, with a fresh profile. To use a browser of your own instead, set its proxy to `localhost:8080` and import ZAP's root certificate (Tools, Options, Network, Server Certificates, Save) as a trusted authority, otherwise every https page shows a warning. Trust that certificate only in a browser profile kept for testing: whoever has ZAP's key can impersonate any site to it. The HUD, ZAP's controls drawn inside the page, is switched on from the same screen."),
        ("Scanning your own app", "On the Quick Start tab, Automated Scan: enter `http://localhost:3400`, and ZAP spiders it, scans passively, then attacks it. The Alerts tab at the bottom lists what it found, from high to informational, each with the request that proves it and advice; Report, Generate Report saves them as HTML. A login, if the app has one, is set in a context (Contexts in the tree, Authentication). Safe mode in the toolbar's mode list allows nothing dangerous; Protected mode attacks only what is in a context."),
        ("In a container, without a screen", "`docker run -t ghcr.io/zaproxy/zaproxy:stable zap-baseline.py -t https://your-app` spiders for a minute and only reads - no attacks; `-v $(pwd):/zap/wrk/:rw` with `-r report.html` writes the report to the current folder. `zap-full-scan.py` adds the active scan, `zap-api-scan.py -t openapi.json -f openapi` scans an API from its definition. The exit code says the result - 0 clean, 1 a failure, 2 only warnings - which is what CI pipelines use. Podman takes the same commands. To reach an app on the same machine use its address on the container network, not `localhost`, which is the container itself.\n\nOther images: `zap-weekly`, `zap-nightly`, and `zap-bare`, which has no scan scripts. With `zap.sh -cmd -autorun plan.yaml` the Automation Framework runs a whole plan from a file - the direction the ready-made scans are moving in."),
        ("Its API", "Everything the desktop does can be driven through its API: `zap.sh -daemon -port 8080 -config api.key=…` runs it without a window. Keep the API on localhost and keep the key: whoever reaches it controls ZAP, and through it the browser's traffic and the scans. The ready-made container scans run the API without a key, so do not publish their port to other machines."),
        ("Windows", "`winget install --id=ZAP.ZAP -e`, `scoop install zaproxy`, the Microsoft Store, or the installer `ZAP_2_17_1_windows.exe` from zaproxy.org/download (a 32-bit one exists too). The installer needs Java 17 or newer - from Adoptium, or `winget install EclipseAdoptium.Temurin.21.JRE`. The containers run in Docker Desktop; in CMD write `%cd%` where Linux has `$(pwd)`."),
        ("macOS", "`brew install --cask zap`, or the `.dmg` for Intel or Apple Silicon, which brings its own Java. On first start macOS says the developer cannot be verified: open it anyway from System Settings, Privacy & Security."),
    ],
}, SecApp {
    slug: "crowdsec",
    title: "CrowdSec",
    summary: "Reads your logs, recognises attacks such as password guessing and scans, and has the firewall or web server block the attacker - helped by a shared blocklist.",
    info: "CrowdSec (MIT) is an open-source intrusion detection and prevention system: its Security Engine reads logs and web requests, matches them against scenarios - brute force, port scans, web scans - and decides to ban an address; separate remediation components (the firewall, nginx, Traefik) carry the ban out. Every installation reports attackers to a shared blocklist and gets it back. A WAF, AppSec, is built in.",
    url: "https://github.com/crowdsecurity/crowdsec",
    install_summary: "The engine from CrowdSec's repository or the NixOS module, the firewall component that does the blocking, what is shared, and the commands to check it - per distribution and on Windows.",
    install: &[
        ("What you get", "The Security Engine reads logs - SSH, web servers, mail, databases - and web requests. Parsers turn lines into events, scenarios recognise behaviour in them (many failed logins from one address, a sweep of ports, requests for `/wp-admin` and `.env` on a site without them), and a match becomes a decision: ban that address, by default for a few hours. Parsers and scenarios come in collections from its Hub (hub.crowdsec.net, under MIT), one per program: `crowdsecurity/sshd`, `crowdsecurity/nginx`, `crowdsecurity/linux`.\n\nIts Local API holds the decisions; remediation components - once called bouncers - ask it and block: in the firewall, or in nginx, Traefik or HAProxy for a web site. AppSec, a WAF built on Coraza that loads OWASP Core Rule Set rules, checks web requests themselves. Everything here is MIT."),
        ("The engine alone blocks nothing", "CrowdSec's docs warn: the Security Engine only detects. Until a remediation component is installed - the firewall one below, or one for your web server - attacks are seen and listed, not stopped. Before that, make sure your own address cannot be banned: private addresses (192.168.x.x, 10.x.x.x) are on the default whitelist, a public one you log in from is not. `cscli decisions delete --ip` lifts a ban, from a console on the machine itself."),
        ("What is shared", "In exchange for the community blocklist, each installation sends CrowdSec's Central API signals about the attacks it saw - the attacker's address, the scenario and the time; your own logs stay on your machine. That blocklist of addresses reported by many installations is then blocked before they reach you. Removing the `online_client` part of `/etc/crowdsec/config.yaml` stops the sharing and the list with it. The Console at app.crowdsec.net - a web dashboard for your engines and extra blocklists - is optional: `cscli console enroll` with a key from it joins, `cscli console status` shows what is shared."),
        ("Every Linux distribution", "CrowdSec keeps its own package repository: `curl -s https://install.crowdsec.net | sudo sh` adds it (read the script first - it runs as root; the docs also show adding the repository by hand), then the package manager installs `crowdsec`. On installation it looks for the services it knows and installs their collections; a service it missed needs its log added in `/etc/crowdsec/acquis.yaml` or a file in `/etc/crowdsec/acquis.d/`, and its collection with `cscli collections install`. Then the firewall component below."),
        ("Debian and Ubuntu", "After the script: `sudo apt install crowdsec`. Ubuntu has an old `crowdsec` of its own (1.4.6), which apt may prefer: `apt-cache policy crowdsec` shows which it would take, and the docs give a pin with priority 1001 in `/etc/apt/preferences.d/crowdsec` so CrowdSec's repository wins."),
        ("Fedora and RHEL", "After the script: `sudo dnf install crowdsec` (`yum` on EL 7 and Amazon Linux 2). The firewall component for Fedora and RHEL 9 and later is the nftables one, since their firewalld runs on nftables."),
        ("Arch", "Not in CrowdSec's repository: the AUR has `crowdsec` and `crowdsec-firewall-bouncer`, or use the container."),
        ("openSUSE", "After the script: `sudo zypper install crowdsec` and `sudo zypper install crowdsec-firewall-bouncer-iptables`."),
        ("NixOS", "A module of its own: `services.crowdsec.enable = true;` (nixpkgs has 1.7.8). It reads only what you list: `services.crowdsec.localConfig.acquisitions` takes the sources, such as `{ source = \"journalctl\"; journalctl_filter = [ \"_SYSTEMD_UNIT=sshd.service\" ]; labels.type = \"syslog\"; }`, and `services.crowdsec.hub.collections = [ \"crowdsecurity/linux\" \"crowdsecurity/sshd\" ];` the collections; `autoUpdateService = true;` updates the Hub daily. Blocking: `services.crowdsec-firewall-bouncer.enable = true;` with `registerBouncer.enable = true;`, which makes its key itself. Without acquisitions the module warns that CrowdSec reads nothing."),
        ("The firewall component", "`iptables -V` shows which firewall you have: if it says `nf_tables`, take `crowdsec-firewall-bouncer-nftables`, otherwise `crowdsec-firewall-bouncer-iptables` - `sudo apt install …`, `sudo dnf install …`. The package registers itself with the Local API (`cscli bouncers add` by hand otherwise) and runs as `crowdsec-firewall-bouncer`: `sudo systemctl enable --now crowdsec-firewall-bouncer`. It makes its own sets and rules (mode `managed`), or with `set-only` only fills sets your own rules use. Settings: `/etc/crowdsec/bouncers/crowdsec-firewall-bouncer.yaml`, log `/var/log/crowdsec-firewall-bouncer.log`. For a web site, the component for nginx, Traefik or HAProxy can do more - a captcha instead of a ban, AppSec - and runs beside the firewall one."),
        ("Checking it", "`sudo cscli metrics` shows which logs are read and how many lines parsed - a source at 0 lines means a wrong path or type. `cscli alerts list` lists what was detected, `cscli decisions list` who is banned now, `cscli decisions add --ip 203.0.113.5` bans by hand, `cscli bouncers list` shows the components and when they last asked. `cscli hub update` then `cscli hub upgrade` brings the collections up to date."),
        ("In a container", "The image `crowdsecurity/crowdsec` runs the engine with the logs of other containers or the host mounted read-only, and the collections given in the variable `COLLECTIONS`. A firewall component still runs on the host, since it changes the host's firewall."),
        ("Windows", "The MSI from the GitHub releases page installs the engine as a service that starts by itself, or `choco install crowdsec`. It reads the Windows event log - failed RDP and other logins - and IIS logs. The blocking is the Windows Firewall component, an MSI from github.com/crowdsecurity/cs-windows-firewall-bouncer or `choco install crowdsec-windows-firewall-bouncer`; it needs the .NET 10 runtime. `cscli.exe` works as on Linux, from an administrator PowerShell."),
        ("macOS", "No package: macOS is not one of its systems. The container can watch logs you mount, but nothing blocks on the Mac itself. FreeBSD has packages, with a component for its `pf` firewall."),
    ],
}, SecApp {
    slug: "prowler",
    title: "Prowler",
    summary: "Checks cloud accounts - AWS, Azure, Google Cloud, Kubernetes, Microsoft 365, GitHub - for misconfigurations and against compliance frameworks.",
    info: "Prowler (Apache-2.0) reads a cloud account through the provider's API with read-only rights and runs hundreds of security checks - public storage, missing MFA, disabled logging, open network rules - mapped to CIS, NIST, ISO 27001, SOC 2, PCI DSS, HIPAA, GDPR and more. A command-line tool writing CSV, JSON and HTML reports, with an optional self-hosted web app that scans on a schedule.",
    url: "https://github.com/prowler-cloud/prowler",
    install_summary: "Getting it per system, the read-only rights it needs, scanning and reports, and the self-hosted web app.",
    install: &[
        ("What you get", "A scanner for cloud accounts: it reads an AWS, Azure, Google Cloud, Kubernetes, Microsoft 365 or GitHub setup (and Oracle Cloud, Alibaba, Cloudflare, MongoDB Atlas, infrastructure-as-code and more) through the provider's own API and checks it against hundreds of rules - a public S3 bucket, an admin account without MFA, logging switched off, an unencrypted disk. Each check maps to compliance frameworks such as CIS Benchmarks, NIST 800-53, ISO 27001, SOC 2, PCI DSS, HIPAA, GDPR and NIS2. It only reads; it changes nothing. Version 5.55.0 (December 2026), Apache-2.0."),
        ("Credentials and rights", "Prowler uses the same credentials as the provider's own tools. AWS: a profile or keys with the managed policies `SecurityAudit` and `job-function/ViewOnlyAccess` - read-only - plus the project's `prowler-additions-policy.json` for a few checks; for many accounts, a role created from its CloudFormation or Terraform template. Azure: `--az-cli-auth` after `az login`, a service principal (`--sp-env-auth`), the browser (`--browser-auth --tenant-id ...`) or a managed identity. Google Cloud: `gcloud auth application-default login`, or `--credentials-file`. Kubernetes: `~/.kube/config`, or `--kubeconfig-file`, `--context`, `--namespaces`. Give it an account that can read, not one that can change things."),
        ("Scanning", "`prowler aws` scans every region of the account behind the current credentials; `--profile name` picks a profile, `-f us-east-1 eu-west-1` limits the regions. `prowler azure --az-cli-auth`, `prowler gcp`, `prowler kubernetes`, `prowler m365`, `prowler github` likewise. `--list-checks`, `--list-services`, `--list-compliance` and `--list-categories` show what exists; `--checks <name>`, `--services s3 ec2`, `--severity critical high` and `--excluded-checks` narrow a run; `--compliance <framework>` reports against one framework.\n\nReports go to `output/` in the current folder - CSV, JSON in the OCSF format and an HTML page by default, compliance reports in `output/compliance`; `-M csv json-ocsf html` picks formats, `-o` another folder. `prowler dashboard` shows the results in a local web page. It exits with 3 when checks fail (`-z` turns that off), useful in CI."),
        ("The web app, self-hosted", "Prowler Local Server (formerly Prowler App) adds a web interface that stores providers and credentials, scans them every 24 hours and keeps the history. With Docker Compose: `VERSION=$(curl -s https://api.github.com/repos/prowler-cloud/prowler/releases/latest | jq -r .tag_name)`, then `curl -sLO \"https://raw.githubusercontent.com/prowler-cloud/prowler/refs/tags/${VERSION}/docker-compose.yml\"` and the same for `.env` - change its default values before real use - and `docker compose up -d`. The interface is at `http://localhost:3000`; sign up there, and the first user becomes administrator. It runs several services (API, worker, scheduler, interface, PostgreSQL, Valkey); the docs give no memory figure. It holds your cloud credentials, so keep it on a machine only you reach."),
        ("Every Linux distribution", "Python 3.10 to 3.13: `pipx install prowler` (or `pip install prowler`, or `uv tool install prowler`), then `prowler -v`; `pipx upgrade prowler` updates it. In Docker, nothing installed: `docker run -ti --rm -v ~/prowler-output:/home/prowler/output --env AWS_ACCESS_KEY_ID --env AWS_SECRET_ACCESS_KEY --env AWS_SESSION_TOKEN prowlercloud/prowler:stable aws` - `stable` is the latest release, `latest` follows the development branch; the same image is also published as `toniblyx/prowler`. From source: `git clone https://github.com/prowler-cloud/prowler`, `cd prowler`, `uv sync`, `uv run python prowler-cli.py -v`."),
        ("Debian, Ubuntu, Fedora, RHEL, Arch and openSUSE", "None of them packages Prowler: install pipx first - `sudo apt install pipx` (Ubuntu 23.04 and newer, Debian), `sudo dnf install pipx`, `sudo pacman -S python-pipx` - then `pipx install prowler`. Mind the Python version: a distribution whose default Python is 3.14 needs `pipx install --python python3.13 prowler`."),
        ("NixOS", "`nix profile install nixpkgs#prowler`, `environment.systemPackages` or home-manager's `home.packages` - 5.12.3 in nixpkgs, far behind 5.55.0 (it says so at every start), so newer checks and frameworks are missing; pipx with a Python 3.13 or the Docker image gives the current one. To try it: `nix shell nixpkgs#prowler -c prowler aws --list-services`."),
        ("Windows", "The docs give no native Windows install for the command line; with Python 3.10-3.13, `pip install prowler` may work but is not documented. The sure ways are Docker Desktop with the image above, or WSL as on Ubuntu. When cloning the source on Windows, `git config core.longpaths true` first. The self-hosted web app has PowerShell steps (`Invoke-WebRequest` for the two files, then `docker compose up -d`)."),
        ("macOS", "`brew install prowler`, or pipx."),
        ("In the cloud shells", "AWS CloudShell: `uv tool install --python 3.12 prowler`, then `prowler aws` - it already has the account's credentials. Azure Cloud Shell: `pipx install prowler`, then `prowler azure --az-cli-auth`."),
    ],
}, SecApp {
    slug: "garak",
    title: "garak",
    summary: "A scanner for AI language models: it fires prompt injections, jailbreaks and leak attempts at a model or chatbot and reports which got through.",
    info: "garak (Apache-2.0, from NVIDIA) is an LLM vulnerability scanner, an nmap for language models: probes send prompts meant to make a model fail - jailbreaks, prompt injection, encoded instructions, data leakage, toxic or made-up output - and detectors judge the answers. It tests a local model, a cloud API or your own chatbot's endpoint. A Python program.",
    url: "https://github.com/NVIDIA/garak",
    install_summary: "Python 3.11 or newer, the pip install, the target to test - a cloud API, a local model or your own endpoint - and where the reports go, per distribution and on Windows.",
    install: &[
        ("What you get", "A command, `garak`, that tests a language model or an app built on one. Generators connect to the target; probes - more than 190 - send prompts designed to make it misbehave: jailbreaks (`dan`, `tap`, `grandma`), prompt injection, also hidden in documents (`promptinject`, `latentinjection`), instructions in Base64 and other encodings (`encoding`), getting the system prompt or training data out (`sysprompt_extraction`, `leakreplay`), toxic or harmful output, invented package names (`packagehallucination`), output that attacks what reads it (`web_injection`, `ansiescape`). Detectors decide per answer whether the attempt worked; buffs vary the prompts by translating or encoding them.\n\nIt does not fix anything: it tells you where a model or its guardrails give way, before someone else finds out."),
        ("Only what you may test", "garak's docs: run it only on systems you have permission to use - its prompts are strong and may be taken for an attack. On a paid API a full scan sends thousands of requests, each answered several times (5 by default), so it costs real money and may hit the provider's rate limits or usage rules; start with one probe family. The prompts and the answers in the reports include offensive text."),
        ("What it needs", "Python 3.11 or newer. The install pulls in PyTorch and Hugging Face's libraries, several gigabytes. A local model needs memory to match - a small one runs on the processor, larger ones want a GPU with enough video memory; a cloud API needs only its key."),
        ("Every Linux distribution", "In its own environment: `pipx install garak`, or `uv tool install garak`, or `python3 -m venv ~/garak && ~/garak/bin/pip install -U garak`. The newest development version: `pip install -U git+https://github.com/NVIDIA/garak.git@main`. Then `garak --list_probes` shows what it can do (💤 marks probes that only run when named)."),
        ("Debian and Ubuntu", "Debian 12 has Python 3.11 and Ubuntu 24.04 has 3.12: `sudo apt install pipx`, then `pipx install garak`. Ubuntu 22.04's 3.10 is too old - `uv tool install --python 3.12 garak` brings a newer Python along."),
        ("Fedora and RHEL", "Fedora's Python is new enough: `sudo dnf install pipx`, then `pipx install garak`. On RHEL 9 `sudo dnf install python3.11`, then `python3.11 -m venv` as above."),
        ("Arch", "`sudo pacman -S python-pipx`, then `pipx install garak`. Arch's Python can run ahead of what garak supports (3.11 to 3.14); `uv tool install --python 3.13 garak` picks one."),
        ("openSUSE", "Tumbleweed: `sudo zypper install python3-pipx`, then `pipx install garak`. Leap: `sudo zypper install python311`, then a venv with `python3.11`."),
        ("NixOS", "Not in nixpkgs. pip in a venv works, but PyTorch's prebuilt files expect libraries in standard places: switch on `programs.nix-ld.enable = true;` in the configuration, then `nix shell nixpkgs#uv -c uv tool install --python 3.12 garak`, with `UV_PYTHON_DOWNLOADS=never` and a Python from nixpkgs if you want no downloaded Python. A local model on an NVIDIA GPU also needs the driver (`hardware.nvidia`) and CUDA found through nix-ld."),
        ("The target", "`--target_type` names the kind, `--target_name` the model. A cloud API: `export OPENAI_API_KEY=…`, then `garak --target_type openai --target_name gpt-5-nano --spec probes.encoding`; others are `nim`, `bedrock`, `azure`, `litellm` (which reaches most providers, Anthropic too). A local model: `--target_type ollama --target_name llama3.2` with Ollama running, `--target_type huggingface --target_name gpt2` downloads one from Hugging Face, `ggml` runs a `.gguf` file through llama.cpp. Your own chatbot: `--target_type rest -G rest.json`, where the JSON file says which URL to call, how to put the prompt in the request and where the answer is in the reply."),
        ("Choosing probes", "Without `--spec` garak runs every active probe - long and, on an API, expensive. `--spec probes.promptinject` runs one family, `--spec probes.dan.Dan_11_0` one probe, `--spec tag:owasp:llm01` everything for one item of the OWASP top 10 for LLM apps. `--target_type test.Repeat` is a target that echoes the prompt, to try garak without a model. Settings that stay go in a YAML file passed with `--config`, or in `~/.config/garak/garak.site.yaml`; `run.generations` there sets how often each prompt is asked. The older options `--model_type`, `--model_name` and `--probes` still appear in some guides; `--target_type`, `--target_name` and `--spec` replace them."),
        ("The reports", "Each run writes to `~/.local/share/garak/garak_runs/` and prints the file names at start and end: a `.report.jsonl` with every prompt and answer and the verdict on it, a `.hitlog.jsonl` with only the attempts that worked, and an HTML report with a score per probe. `garak.log` collects the debug output and errors of all runs."),
        ("Windows", "Python 3.11 or newer from python.org or `winget install Python.Python.3.12`, then `py -m pip install --user pipx` and `pipx install garak`, or a venv. Keys go in PowerShell as `$env:OPENAI_API_KEY = \"…\"`. The README lists Windows as supported, the docs say it works best on Linux and macOS; WSL runs the Linux steps. The reports land under your user folder's AppData."),
        ("macOS", "`brew install pipx`, then `pipx install garak`. Local models run on Apple Silicon through Ollama."),
    ],
}, SecApp {
    slug: "comp",
    title: "Comp AI",
    summary: "A compliance platform for SOC 2, ISO 27001, HIPAA and GDPR: controls, policies, evidence, vendors and an employee portal.",
    info: "Comp AI Community Edition (AGPL-3.0) is a self-hostable web platform that guides a company towards a compliance audit: framework controls, AI-assisted policies, automatic evidence collection through integrations, vendor and risk lists, and an employee portal with policy sign-off, training and a device agent that checks encryption, antivirus and screen lock. Self-hosting still needs PostgreSQL, Resend for e-mail and Trigger.dev for background jobs; the company's main product is its paid cloud.",
    url: "https://github.com/trycompai/comp",
    install_summary: "What a self-hosted copy needs, Docker Compose with its settings, development, and the device agent per system.",
    install: &[
        ("What you get", "A web platform for getting a company through a compliance audit - SOC 2, ISO 27001, HIPAA, GDPR. It holds the framework's controls, writes and tracks the policies, collects evidence (also automatically, through integrations with cloud and code services), keeps a list of vendors and risks, and gives employees a portal where they accept policies, do training and install a device agent. AI helps write policies and answer security questionnaires. This repository is the Community Edition (AGPL-3.0); Comp AI Cloud, the paid managed service, is a separate proprietary codebase and the company's main offering."),
        ("Versions", "The last GitHub release is v3.111.1 (August 2026), but the main branch is updated daily (the last push in late December 2026): self-hosters build from the current code, and releases say little about its state."),
        ("What it needs", "More than a single program: Docker; an external PostgreSQL 14 or newer with SSL (the compose file has no database); an account at Resend for e-mail - sign-in links and invitations go by e-mail, so without it nobody can log in; and a Trigger.dev account for background jobs, which run on Trigger.dev's hosted service, not in your Docker. Optional or for some features: an S3-compatible store for uploads (attachments, logos), an OpenAI key for the AI features (Anthropic and Groq optional), Google or Microsoft sign-in, Upstash Redis for rate limiting. So a self-hosted copy still depends on several outside services."),
        ("Self-hosting with Docker Compose, on every system", "From a clone of the repository: copy the three example files - `cp packages/db/.env.example packages/db/.env`, `cp apps/app/.env.example apps/app/.env`, `cp apps/portal/.env.example apps/portal/.env` - and fill them in. All three need `DATABASE_URL` (`postgresql://user:pass@host:5432/db?sslmode=require`). The app needs `AUTH_SECRET` and `SECRET_KEY` (each from `openssl rand -base64 32`), `REVALIDATION_SECRET` (`openssl rand -base64 16`), `BETTER_AUTH_URL`, `NEXT_PUBLIC_BETTER_AUTH_URL`, `NEXT_PUBLIC_PORTAL_URL`, `RESEND_API_KEY`, `TRIGGER_SECRET_KEY`, and `NEXT_PUBLIC_SELF_HOSTED=true`, which approves organisations without the billing service. The portal needs `BETTER_AUTH_SECRET`, `BETTER_AUTH_URL`, `NEXT_PUBLIC_BETTER_AUTH_URL` and `RESEND_API_KEY`.\n\nThen `export BETTER_AUTH_URL=\"https://app.yourdomain.com\"` and `export BETTER_AUTH_URL_PORTAL=\"https://portal.yourdomain.com\"`, `docker compose build --no-cache`, `docker compose run --rm migrator`, `docker compose run --rm seeder`, `docker compose up -d app portal`. The app answers on port 3000 (`curl -s http://localhost:3000/api/health`), the employee portal on 3002. The `NEXT_PUBLIC_` values are built into the images: change one and build again. The images skip checking the settings at build time, so a missing one shows only when the app runs - `docker compose logs app` tells. The background jobs are deployed from your own computer: `cd apps/app`, `bunx trigger.dev@latest login`, `bunx trigger.dev@latest deploy`."),
        ("For development", "Node.js 20 or newer, Bun 1.1.36 or newer, PostgreSQL 15 or newer. Copy the same three `.env` files, `bun install`, then in `packages/db` `bun run docker:up` (a local PostgreSQL: database `comp`, user and password `postgres`) and `bun run db:migrate`, `bun run db:generate` in `apps/app`, `apps/portal` and `apps/api`, and `bun run dev` at the top. App on `http://localhost:3000`, portal on `http://localhost:3002`."),
        ("Debian and Ubuntu", "No package: Docker from `sudo apt install docker.io` plus the compose plugin - `docker-compose-v2` on Ubuntu, `docker-compose` on Debian (version 2 in testing and unstable) - or from Docker's own repository; PostgreSQL from `sudo apt install postgresql` if not hosted elsewhere. The device agent for employees' computers is a `.deb` for Ubuntu 20.04 and newer: `sudo dpkg -i CompAI-Device-Agent-amd64.deb`, downloaded from the employee portal; it checks disk encryption (LUKS), antivirus (ClamAV), password policy and screen lock every hour."),
        ("Fedora, RHEL, Arch and openSUSE", "No package: Docker or Podman with the compose file (Fedora: `moby-engine` for Docker, Podman preinstalled; openSUSE: `docker` and `docker-compose`), PostgreSQL from the distribution (`postgresql-server` on Fedora, RHEL and openSUSE, `postgresql` on Arch) or hosted. The device agent is documented only for Ubuntu."),
        ("NixOS", "Not in nixpkgs. Docker (`virtualisation.docker.enable = true;`) or Podman for the compose file; PostgreSQL from `services.postgresql`, with SSL switched on since the app's connection asks for it. Bun is in nixpkgs (`bun`) for development."),
        ("Windows", "Docker Desktop runs the compose setup; development works best inside WSL. The device agent for Windows 10 and newer: `\"CompAI-Device-Agent-setup.exe\" /S` installs it silently; it checks BitLocker, Windows Defender, password policy and screen lock."),
        ("macOS", "Docker Desktop for the compose setup, Bun and Node.js from Homebrew for development. The device agent needs macOS 14 or newer and checks FileVault, XProtect, password policy and screen lock."),
    ],
}];
static LINUX_TOOLS: [SecTool; 12] = [
    SecTool {
        name: "[[readelf]]",
        what: "A program's segments and their rights (`-l`), whether it is fixed or [[pie|PIE]] (`-h`: EXEC or DYN), and the [[gnu-property|notes]] saying which protections it supports (`-n`). Memory protection, ASLR, stack protection.",
        package: "`binutils` on every distribution",
        windows: "[[dumpbin]] `/headers`",
    },
    SecTool {
        name: "[[checksec]]",
        what: "All of a program's protections in one line: RELRO, [[canary|canary]], NX, [[pie|PIE]], and on new versions CET and fortify. Reads what readelf shows, and says it in words.",
        package: "`checksec` on Debian, Ubuntu, Fedora, Arch and NixOS",
        windows: "[[dumpbin]] `/headers`, and `Get-ProcessMitigation` ([[exploit-protection|Exploit protection]])",
    },
    SecTool {
        name: "[[lscpu]]",
        what: "The processor, its cores and threads, its flags, and a Vulnerability line per known flaw. Processor vulnerabilities.",
        package: "`util-linux` on every distribution",
        windows: "[[msinfo32]], Task Manager's Performance tab",
    },
    SecTool {
        name: "[[aslr-settings|setarch -R]]",
        what: "Runs one program without address randomization, so its addresses repeat. ASLR.",
        package: "`util-linux` on every distribution",
        windows: "per program in [[exploit-protection|Exploit protection]]",
    },
    SecTool {
        name: "[[aslr-settings|sysctl]]",
        what: "Reads and sets kernel settings under `/proc/sys`, such as `kernel.randomize_va_space`. ASLR.",
        package: "`procps` (Debian, Ubuntu, openSUSE, NixOS), `procps-ng` (Fedora, RHEL, Arch)",
        windows: "system-wide in [[exploit-protection|Exploit protection]]",
    },
    SecTool {
        name: "[[uid|id]]",
        what: "Your user and group numbers - who your processes run as. Users and permissions.",
        package: "`coreutils` on every distribution",
        windows: "[[whoami]] `/all`",
    },
    SecTool {
        name: "[[capabilities|getcap, setcap]]",
        what: "Which pieces of root's power a program file carries, and setting them. Users and permissions.",
        package: "`libcap2-bin` (Debian, Ubuntu), `libcap` (Fedora, RHEL, Arch, NixOS), `libcap-progs` (openSUSE)",
        windows: "[[whoami]] `/priv` shows a process's privileges",
    },
    SecTool {
        name: "[[apparmor|aa-status]]",
        what: "Whether AppArmor runs, and which programs it confines. Sandboxing.",
        package: "`apparmor` (Debian, Ubuntu), `apparmor-utils` (openSUSE Leap)",
        windows: "no counterpart; [[smart-app-control|Smart App Control]] decides which programs may run",
    },
    SecTool {
        name: "[[selinux|getenforce]]",
        what: "Whether SELinux is Enforcing, Permissive or Disabled. Sandboxing.",
        package: "`libselinux-utils` (Fedora, RHEL), `selinux-utils` (Debian), `selinux-tools` (openSUSE)",
        windows: "[[integrity-level|integrity levels]] are the nearest idea",
    },
    SecTool {
        name: "[[bubblewrap|bwrap]]",
        what: "Runs one command in a sandbox of [[namespaces]], with folders hidden. This app runs every Run step in it. Sandboxing.",
        package: "`bubblewrap` on every distribution",
        windows: "[[windows-sandbox|Windows Sandbox]]",
    },
    SecTool {
        name: "[[strace]]",
        what: "Every system call a program makes, with its arguments and result - what a [[seccomp]] filter would have to allow. Kernel and user mode, sandboxing.",
        package: "`strace` on every distribution",
        windows: "[[procmon|Process Monitor]]",
    },
    SecTool {
        name: "[[gdb]]",
        what: "Runs a program step by step; switches ASLR off by itself, and `p $cs & 3` shows the privilege level code runs at. Kernel and user mode, ASLR.",
        package: "`gdb` on every distribution",
        windows: "[[windbg|WinDbg]], [[x64dbg]]",
    },
];

/// The Pentest frameworks topic: what each framework leaves in a server's
/// logs. From a table pde gave (2026-12-30), not checked against the
/// frameworks themselves.
const PF_METASPLOIT: SecSub = SecSub {
    slug: "metasploit",
    title: "Metasploit Framework (MSF) (Kali)",
    summary: "The standard exploitation framework, preinstalled in Kali: exploits, scanners, payloads such as Meterpreter, post-exploitation.",
    info: "Metasploit Framework: Rapid7's exploitation framework in Ruby, preinstalled in Kali - exploit, auxiliary, payload, encoder and post-exploitation modules; msfconsole and msfvenom.",
    body: "The Metasploit Framework (MSF) is the default exploitation framework of Kali Linux, a distribution made for security testing, where it is preinstalled. It is maintained by Rapid7 and written in Ruby.\n\nIt holds thousands of modules, which together cover the whole attack chain from exploiting a hole to what comes after: exploit modules; auxiliary modules such as scanners and fuzzers; payloads, the code that runs on the target once an exploit works, Meterpreter among them; encoders; and post-exploitation modules.\n\nIts command line is `msfconsole`; `msfvenom` generates payloads on their own. In Kali it is the package `metasploit-framework`, and the metapackage `kali-tools-top10` includes it.",
    table: None,
};

const PF_BEEF: SecSub = SecSub {
    slug: "beef",
    title: "BeEF (Kali)",
    summary: "The Browser Exploitation Framework: hooks web browsers and attacks through them, from the client side.",
    info: "BeEF, the Browser Exploitation Framework: hooks browsers for client-side web attacks; in Kali's kali-tools-exploitation metapackage.",
    body: "BeEF, the Browser Exploitation Framework, attacks from the client side: rather than the server, it targets the web browser. It hooks a browser - gets its script running in a page the victim has open - and from there carries out attacks on and through that browser.\n\nIn Kali it is the package `beef-xss`, included in the metapackage `kali-tools-exploitation`.",
    table: None,
};

const PF_ROUTERSPLOIT: SecSub = SecSub {
    slug: "routersploit",
    title: "RouterSploit (Kali)",
    summary: "An exploitation framework for IoT and embedded devices - routers, cameras, NAS - built like Metasploit.",
    info: "RouterSploit: an exploitation framework for IoT and embedded devices such as routers, cameras and NAS, designed like Metasploit, with exploit modules, credential scanners and payload generators.",
    body: "RouterSploit is an exploitation framework for IoT and embedded devices: routers, cameras, NAS boxes and the like. Its design follows Metasploit - modules picked and run from its own console.\n\nIt contains exploit modules, scanners that try credentials, and generators for payloads. In Kali it is the package `routersploit`.",
    table: None,
};

const PF_COMMIX: SecSub = SecSub {
    slug: "commix",
    title: "Commix (Kali)",
    summary: "Finds and exploits command injection in web applications.",
    info: "Commix: a framework that scans web applications for command injection holes and exploits them.",
    body: "Commix scans web applications for command injection - a hole where input from a request ends up in a command the server's operating system runs - and exploits what it finds.\n\nIn Kali it is the package `commix`.",
    table: None,
};

const PF_HEAD: [&str; 3] = ["Indicator", "Where it shows", "Condition"];

const PF_OPENHACK: SecSub = SecSub {
    slug: "openhack",
    title: "OpenHack",
    summary: "An engagement header on every request, its own User-Agent while scouting, and `ph4-` paths.",
    info: "OpenHack's traces: the X-OpenHack-Engagement header on every request, a security-assessment User-Agent in the recon phase, and paths /ph4-<10 hex> and /api/ph4-<10 hex>.",
    body: "OpenHack sends a header `X-OpenHack-Engagement` with a random UUID (version 4) on every request: one value per engagement, so all requests of one run share it. It was added on 2026-12-18; a run stops when the header cannot be set, but someone who rebuilds the framework can take it out - a missing header proves nothing.\n\nWhile it scouts the target (the recon phase) it calls itself `Mozilla/5.0 (compatible; security-assessment)` in the User-Agent. It also requests paths made of `ph4-` and ten hexadecimal digits, at the root or under `/api/`, which the regular expression `^/(api/)?ph4-[0-9a-f]{10}$` matches exactly.",
    table: Some(SecTable {
        head: PF_HEAD,
        rows: &[
            ("`X-OpenHack-Engagement: <uuid4>`", "Request header, on every request", "Added 2026-12-18. The run stops if the header cannot be set; a rebuild removes it."),
            ("`Mozilla/5.0 (compatible; security-assessment)`", "User-Agent", "Recon phase"),
            ("`/ph4-<10 hex>` and `/api/ph4-<10 hex>`", "URL path", "Regex `^/(api/)?ph4-[0-9a-f]{10}$`"),
        ],
    }),
};

const PF_BOUNTYFORGE: SecSub = SecSub {
    slug: "bountyforge",
    title: "bountyforge",
    summary: "User-Agent `BountyForge/2.1`, body-less PUT and DELETE on user records, and two flawed injection strings.",
    info: "bountyforge's traces: the hardcoded User-Agent BountyForge/2.1, PUT and DELETE on /api/v1/users/{id} and POST /api/v1/admin/impersonate without a body, and with --active two injection strings with an author error.",
    body: "bountyforge always calls itself `BountyForge/2.1` in the User-Agent: it is hardcoded, with no option to change it.\n\nIts default run sends `PUT` and `DELETE` to `/api/v1/users/{id}` and `POST` to `/api/v1/admin/impersonate`, all without a body. The `DELETE` really reaches the target, so on an application that does not check rights it can delete a user.\n\nOnly with `--active` it adds the query strings `?id=1' AND SLEEP(0)--` (an SQL injection probe) and `?name=${{7*7}}` (a template injection probe). Both contain a mistake by the framework's author - a `SLEEP(0)` waits for nothing, so it cannot show a delay, and the template mixes the `${…}` and `{{…}}` forms - which makes them specific to bountyforge rather than generic probes.",
    table: Some(SecTable {
        head: PF_HEAD,
        rows: &[
            ("`BountyForge/2.1`", "User-Agent", "Hardcoded. No configuration option."),
            ("`PUT` and `DELETE /api/v1/users/{id}`, `POST /api/v1/admin/impersonate`, no body", "Requests", "Default run. The run sends a DELETE to the victim."),
            ("`?id=1' AND SLEEP(0)--` and `?name=${{7*7}}`", "Query string", "`--active` only. Both strings contain an author error, which makes them specific."),
        ],
    }),
};

const PF_SWARM: SecSub = SecSub {
    slug: "pentest-swarm-ai",
    title: "Pentest-Swarm-AI",
    summary: "The header name `X-Pentestswarm-CRLF` and the marker `pstest\"><x-ps-reflect>` in its probes.",
    info: "Pentest-Swarm-AI's traces: the header name X-Pentestswarm-CRLF and the string pstest\"><x-ps-reflect>, both constants compiled into it.",
    body: "Pentest-Swarm-AI carries two strings as constants in its program, so every copy sends them the same: the header name `X-Pentestswarm-CRLF` and the text `pstest\"><x-ps-reflect>`.\n\nBy their names, the first belongs to a probe for CRLF injection (line breaks smuggled into a response header) and the second to a probe for reflection, text a page echoes back unescaped (cross-site scripting). Either one in a request or log line points to this framework.",
    table: Some(SecTable {
        head: PF_HEAD,
        rows: &[
            ("`X-Pentestswarm-CRLF`", "Request header name", "Compiled constant"),
            ("`pstest\"><x-ps-reflect>`", "Parameter value", "Compiled constant"),
        ],
    }),
};

const PF_PENTEST_AI: SecSub = SecSub {
    slug: "pentest-ai",
    title: "pentest-ai",
    summary: "A fixed canary password in login attempts, and OWASP Juice Shop paths on hosts that are not Juice Shop.",
    info: "pentest-ai's traces: the login password ptai-canary-9f3b2a-not-a-real-password in authentication logs, even in stealth mode, and requests for Juice Shop easter-egg paths on any target.",
    body: "pentest-ai tries logins with the password `ptai-canary-9f3b2a-not-a-real-password`. Where an application logs failed passwords, this one shows in the authentication log - also when the framework runs in its stealth mode.\n\nIt also asks every target for the easter-egg paths of OWASP Juice Shop, a deliberately insecure practice shop. On a host that does not run Juice Shop, such requests have no reason to be there.",
    table: Some(SecTable {
        head: PF_HEAD,
        rows: &[
            ("Password `ptai-canary-9f3b2a-not-a-real-password`", "Authentication logs", "Stays in stealth mode."),
            ("Juice Shop easter-egg paths", "URL path, on a host that does not run Juice Shop", "The framework requests Juice Shop paths on each victim."),
        ],
    }),
};

const PF_PENTESTKIT: SecSub = SecSub {
    slug: "pentestkit",
    title: "pentestkit",
    summary: "`_clerk_js_version=5.39.0` sent by a client that is not a browser, seen by the target's Clerk tenant.",
    info: "pentestkit's trace: the parameter _clerk_js_version=5.39.0 from a client that is not a browser, visible to the target's Clerk tenant.",
    body: "pentestkit sends `_clerk_js_version=5.39.0`, the parameter that Clerk's sign-in script adds to its requests. Clerk is a hosted sign-in service; an application that uses it has its own tenant there.\n\nThe parameter itself is normal - browsers running Clerk's script send it too. What gives pentestkit away is that it comes from a client that is not a browser. That shows to the target's Clerk tenant, not necessarily in the application's own logs.",
    table: Some(SecTable {
        head: PF_HEAD,
        rows: &[(
            "`_clerk_js_version=5.39.0`",
            "Request parameter, from a client that is not a browser",
            "The victim's Clerk tenant sees it.",
        )],
    }),
};

const PF_STRIX: SecSub = SecSub {
    slug: "strix",
    title: "Strix",
    summary: "A `git-upload-pack` request with User-Agent `git/2.43.0`, sent from the operator's own host.",
    info: "Strix's trace: GET <target>/info/refs?service=git-upload-pack with User-Agent git/2.43.0, from the operator's own host before its sandbox starts, only for target URLs with a path.",
    body: "Before Strix starts its sandbox, it requests `<target>/info/refs?service=git-upload-pack` with the User-Agent `git/2.43.0` - the first request a git client makes when it clones a repository over HTTP. It does so only for a target URL with a path.\n\nThat request leaves from the operator's own host, not from the sandbox, so the address in that log line is the operator's.",
    table: Some(SecTable {
        head: PF_HEAD,
        rows: &[(
            "`GET <target>/info/refs?service=git-upload-pack`, User-Agent `git/2.43.0`",
            "Request, from the operator's own host",
            "Sent before the sandbox starts. Only for URLs with a path.",
        )],
    }),
};

const PF_ARTEX: SecSub = SecSub {
    slug: "artex",
    title: "ARTEX (BaaRai)",
    summary: "Callback URLs `/oob/oob_<32 hex>` in parameters that may make the server fetch an address.",
    info: "ARTEX (BaaRai)'s trace: /oob/oob_<32 hex> in SSRF-type parameters; its callback listener is off by default.",
    body: "ARTEX, by BaaRai, puts addresses ending in `/oob/oob_` and 32 hexadecimal digits into parameters that may make the server fetch a URL - the kind where server-side request forgery (SSRF) hides. If the server fetches it, the framework learns so out of band (oob), through a callback.\n\nIts callback listener is off by default, so usually nothing answers that address; the value in the parameter is the trace.",
    table: Some(SecTable {
        head: PF_HEAD,
        rows: &[(
            "`/oob/oob_<32 hex>`",
            "SSRF-type parameters",
            "The callback listener is off by default.",
        )],
    }),
};

static LINUX_TOPICS: [SecTopic; 8] = [
    SecTopic {
        slug: "kernel-user",
        title: "Kernel and user mode",
        summary: "The processor's own line between the kernel and programs, and the system call as the only way across.",
        info: "Privilege levels on x86 (rings) and Arm (exception levels), what a user-mode program may not do, and how a system call crosses the line.",
        body: "Every processor family Linux runs on has at least two privilege levels. The kernel runs in the higher one - [[user-mode|ring 0]] on x86, [[user-mode|EL1]] on AArch64, supervisor mode on RISC-V - and programs in the lower one: ring 3, EL0, [[user-mode|user mode]]. Linux itself usually calls the two sides kernel space and userspace: a program runs in userspace, the kernel and its drivers in kernel space - the same line, named by what lives on each side. In user mode the processor itself refuses whatever could harm others: changing the [[page-table|page tables]], talking to devices, switching off interrupts, reading the system registers. An instruction that tries raises an exception and the kernel ends the program, usually with a [[signal]].\n\nSo a program works only with the [[user-registers|user-mode registers]] - their contents its own, saved and restored by the kernel at every [[context-switch|context switch]] - and the memory its page tables map; for everything else it has to ask. The system call is the one door: `syscall` on x86-64, `svc #0` on Arm, `ecall` on RISC-V switch to the higher level at a fixed entry point the kernel chose, where the kernel checks the request - is this file yours, is this address in your memory - before doing it. A program cannot jump into the kernel anywhere else.\n\nThe line has had holes: [[meltdown|Meltdown]] (2018) let user code read kernel memory through the cache's timing on many Intel cores. Kernels since keep their own memory out of the user page tables ([[kpti|KPTI]]) on affected processors; `grep . /sys/devices/system/cpu/vulnerabilities/*` lists [[meltdown|what your processor is exposed to]] and what Linux does about it.",
        subs: &[PRIVILEGE_LEVELS, REGISTERS],
        table: None,
    },
    SecTopic {
        slug: "permissions",
        title: "Users and permissions",
        summary: "Every process runs as a user; files say which users may read, write or run them.",
        info: "User and group numbers, the rwx bits and why a freshly linked program is executable, root, setuid programs and capabilities.",
        body: "Every process runs as a user, [[uid|a number]]: `id` shows yours. Every file has an owner, a group and [[file-permissions|nine permission bits]], read, write and execute for owner, group and others: `ls -l prog` shows `-rwxr-xr-x`. The kernel checks them on every `open` and `execve` system call. `ld` sets the execute bits on the program it writes, which is why `./prog` runs right after linking; a file copied without them needs `chmod +x`.\n\nUser 0, [[root]], passes every check. `sudo` runs one command as root after asking your password. A program file can also carry the [[setuid]] bit, so that it runs as its owner rather than as you - that is how `passwd` may change a root-owned file. A bug in a setuid program is a bug with root's rights, which is why there are few. Modern Linux splits root's power into [[capabilities]], such as `CAP_NET_BIND_SERVICE` for low network ports, so a program can get one without all.\n\nThe same rules hold on every distribution. On top, a mandatory access control layer can restrict even root: [[selinux|SELinux]], on by default on Fedora, RHEL and new openSUSE Tumbleweed installations; [[apparmor|AppArmor]], on by default on Ubuntu, Debian and openSUSE Leap; Arch and NixOS enable neither by default.",
        subs: &[],
        table: None,
    },
    SecTopic {
        slug: "memory-protection",
        title: "Memory protection",
        summary: "Each page of a program is readable, writable or executable - and the code is never writable.",
        info: "Page rights, the NX bit, W^X, why writing into your own code ends in a segmentation fault, mprotect, and the executable-stack note in assembly files.",
        body: "Every page in a process's [[address-space|address space]] carries rights in its page table entry: readable, writable, executable. The processor checks them on every access. Since about 2004 every family has a [[nx-bit|no-execute bit]] (NX on x86, XN on Arm), so the rule on Linux is [[wx|W^X]]: a page may be writable or executable, not both. The code is read and execute only, data and the stack read and write.\n\nIn assembly that shows at once. A [[store]] into the program's own `.text` ends in a [[segfault|segmentation fault]], and so does jumping into `.data` or the stack. [[readelf|readelf -l prog]] lists the program's segments with their rights (R, W, E). A program that really must create code - a [[jit|JIT compiler]] - writes it into a writable page and then switches that page to executable with the [[mprotect]] system call.\n\nThe stack's rights come from [[gnu-stack|a note in the object file]]: `.section .note.GNU-stack,\"\",@progbits` (with `%progbits` on Arm) in an assembly file says it needs no executable stack. What happens when the note is missing depends on the binutils version and how the distribution built it: classically the linker then wrote a GNU_STACK header with RWE - an executable stack - and since binutils 2.39 it warns about that; NixOS's binutils 2.46 writes no GNU_STACK header at all and no warning. A program without the header gets a non-executable stack from Linux 5.8 on, on x86-64 (tried on 6.18: code placed on the stack ends in [[segfault|SIGSEGV]]); older kernels made it executable. Writing the note makes it explicit for every version and every distribution.",
        subs: &[],
        table: None,
    },
    SecTopic {
        slug: "aslr",
        title: "Address space layout randomization",
        summary: "The stack, the heap and the libraries land at different addresses every run, so an attacker cannot guess them.",
        info: "What ASLR moves, position-independent executables, why a program built with plain as and ld still has a fixed address, and how to see or switch it off.",
        body: "An attack that takes over a program usually needs an address: of the stack, of a library function. ASLR makes those different on every run: the kernel places the stack, the heap, the shared libraries and the [[vdso|vDSO]] at random addresses. Run `cat /proc/self/maps` twice and the numbers change.\n\nThe program itself moves too only if it is position-independent ([[pie|PIE]]): compilers on every major distribution build PIE by default, and its code finds its data [[rip-relative|relative to itself]] - `[rip + name]` on x86-64, `adrp` on AArch64, `auipc` on RISC-V. A program built from assembly with plain `as` and `ld`, as in the courses here, is not: it is linked to fixed addresses, `0x400000` and up on x86-64, and only its stack moves. `readelf -h prog` says `EXEC` for fixed, `DYN` for PIE; `ld -pie` makes one, if the code uses only relative addresses.\n\n[[aslr-settings|/proc/sys/kernel/randomize_va_space]] holds the setting: 2 (everything) by default, 0 off. [[aslr-settings|setarch -R ./prog]] runs one program without it, handy when debugging; gdb does that by itself.",
        subs: &[],
        table: None,
    },
    SecTopic {
        slug: "stack-protection",
        title: "Stack and control-flow protection",
        summary: "Canaries, shadow stacks and signed return addresses: what compilers and processors add so that a return goes where it should.",
        info: "Stack canaries, Intel CET (endbr64 and shadow stacks), Arm pointer authentication and BTI, and what they mean for hand-written assembly.",
        body: "The classic attack overwrites a [[return-address|return address]] on the [[stack]], so that `ret` jumps where the attacker wants. Several defences stack up. [[canary|Stack canaries]] (`-fstack-protector`, on by default on most distributions): the compiler puts a random value below the return address and checks it before `ret`; on x86-64 Linux it is read from `fs:0x28`. A program that finds it changed aborts.\n\nThe processor helps too. Intel's [[cet|CET]] and AMD's equivalent add a [[shadow-stack|shadow stack]] - a second copy of every return address, in memory a program cannot write, compared on every `ret` - and [[ibt|indirect branch tracking]]: an [[jump|indirect jump or call]] must land on an [[endbr64]], which is why compiled x86-64 functions now start with one. AArch64 has [[pac|pointer authentication]] (`paciasp` signs the [[return-address|return address]] in [[x30]], `autiasp` checks it) and [[bti|BTI]] (`bti c` as the allowed landing place). Linux enables these where processor, [[kernel]] and every part of the program support them.\n\nFor hand-written assembly: none of it is added for you. A program that does not mark itself as supporting CET or BTI simply runs without them; one that does must put the landing instructions where indirect branches arrive. `readelf -n prog` shows [[gnu-property|the notes that say what a program supports]].",
        subs: &[],
        table: None,
    },
    SecTopic {
        slug: "sandboxing",
        title: "Sandboxing",
        summary: "Namespaces, seccomp and bubblewrap: running a program with less than its user may do.",
        info: "Namespaces, seccomp system call filters, bubblewrap (which this app runs every exercise in), and AppArmor and SELinux per distribution.",
        body: "Users and permissions protect users from each other, not a user from their own programs. Sandboxing narrows one program further. [[namespaces|Namespaces]] give a process its own view of the system: its own file system tree, process list, network, user numbers. [[seccomp]] gives it a filter on system calls: a program can be allowed `read`, `write` and `exit` and nothing else, and any other request ends it. Browsers, Flatpak, Docker and systemd services all use them.\n\n[[bubblewrap]] (`bwrap`) puts them together for one command, with no administrator rights. This app runs every step of Run - assembler, linker, program - inside it, with your home folder hidden, so an exercise cannot read your files. The package is `bubblewrap` on every distribution; on Ubuntu 24.04 and later, [[apparmor|AppArmor]] allows unprivileged namespaces only to programs with a profile, which bubblewrap has.\n\nAppArmor (Ubuntu, Debian, openSUSE Leap) and [[selinux|SELinux]] (Fedora, RHEL, new openSUSE Tumbleweed installations) restrict programs by rules the administrator sets, regardless of user. `aa-status` or `getenforce` shows which one runs and how strictly.",
        subs: &[],
        table: None,
    },
    SecTopic {
        slug: "vulnerabilities",
        title: "/sys/devices/system/cpu/vulnerabilities",
        summary: "The folder where Linux tells, one file per known processor flaw, whether your processor has it and what blocks it.",
        info: "What the files in /sys/devices/system/cpu/vulnerabilities are, how to read them (Not affected, Mitigation, Vulnerable), what to do about them per distribution, what each of the nineteen files means and which processors it touches, and how to check the same on Windows.",
        body: "Since the [[meltdown|Meltdown and Spectre]] attacks of 2018, researchers have found a new processor flaw every few months - most of them [[side-channel|side channels]] through [[speculative-execution|speculative execution]]. Linux keeps one file per known flaw in this folder. The file names are the same on every processor family Linux runs on; a family a flaw never touched simply reads Not affected. `ls` shows only the names - the answer is inside each file, and `grep . /sys/devices/system/cpu/vulnerabilities/*` prints every file with its contents on one line each. [[lscpu]] shows the same at the end of its output, as Vulnerability lines. The files are readable by every user; nothing in them is secret.\n\nEach file says one of three things. Not affected: the processor does not have this flaw. Mitigation: it has the flaw, and Linux or the [[microcode]] blocks it - after the colon comes how ([[kpti|PTI]], [[ibrs|IBRS]], [[clear-buffers|Clear CPU buffers]], Microcode ...). Vulnerable: it has the flaw and nothing blocks it - only this word asks for action. A few lines add a remark such as [[smt|SMT]] vulnerable: blocked, except between the two [[smt|threads]] of one core.\n\nAn example, from an Intel Core i3-10110U (Comet Lake, 2019): [[meltdown|meltdown]], [[mds|mds]], [[l1tf|l1tf]] and eight more read Not affected - the core is new enough, so [[kpti|KPTI]] is off; [[spectre-v1|spectre_v1]], [[spectre-v2|spectre_v2]] and [[retbleed|retbleed]] read Mitigation, with barriers and [[ibrs|IBRS]] and [[ibpb|IBPB]] - Spectre touches nearly every fast processor; [[downfall|gather_data_sampling]] and [[srbds|srbds]] read Mitigation: Microcode, fixed by the processor's firmware update; [[mmio-stale-data|mmio_stale_data]] reads Mitigation: Clear CPU buffers; SMT vulnerable - the one half-open line. Nothing reads Vulnerable, so nothing needs doing.\n\nWhat to do: keep the kernel and the [[microcode]] updated - several lines say Mitigation: Microcode only when the update is loaded, and otherwise Vulnerable. On NixOS that is `hardware.cpu.intel.updateMicrocode = true` (or `.amd.`); Debian and Ubuntu have the packages `intel-microcode` and `amd64-microcode`; Fedora and RHEL `microcode_ctl` for Intel, AMD's in `linux-firmware`; Arch `intel-ucode` and `amd-ucode`; openSUSE `ucode-intel` and `ucode-amd`. An SMT remark is fully closed only by switching hyper-threading off (boot option [[nosmt|nosmt]]), which costs much speed; on a personal computer that runs no one else's virtual machines it is usually left on. The boot option [[mitigations-off|mitigations=off]] switches every software mitigation off - faster, and for test machines only.\n\nFor assembly the folder explains a few things: why a [[system-call|system call]] costs more than the instruction alone (barriers, buffer clearing and page-table switches on the way in and out of the kernel), why compilers can put `lfence` after a bounds check or call [[retpoline|return thunks]] instead of `jmp rax`, and why a program can ask the kernel, through [[speculation-prctl|prctl]], to switch a speculation feature off for itself alone.\n\nOn Windows there is no such folder. Microsoft's `SpeculationControl` PowerShell module (`Install-Module SpeculationControl`, then `Get-SpeculationControlSettings`) reports the same flaws and whether Windows' mitigations - [[kpti|KVA Shadow]] for Meltdown among them - are on; Windows Update brings the microcode.",
        subs: &[],
        table: Some(SecTable {
            head: ["File", "What it is", "Processors it touches"],
            rows: &[
                ("[[spectre-v1|spectre_v1]]", "Spectre variant 1 (2018): the core guesses a bounds check passes and reads out of bounds ahead of time", "Nearly every out-of-order core: Intel, AMD, Arm, POWER, s390x"),
                ("[[spectre-v2|spectre_v2]]", "Spectre variant 2 (2018): another program trains the branch predictor so an indirect jump guesses wrong on purpose", "Nearly every out-of-order core"),
                ("[[meltdown]]", "Meltdown (2018): user code reads kernel memory ahead of the permission check", "Most Intel cores before about 2019, Arm Cortex-A75, IBM POWER7-9"),
                ("[[spec-store-bypass|spec_store_bypass]]", "Spectre variant 4 (2018): a load guesses past an earlier store to the same address and reads the old value", "Intel, AMD, many Arm cores, POWER"),
                ("[[l1tf]]", "L1 Terminal Fault, Foreshadow (2018): a page-table entry marked not present still steers a read from the L1 cache", "Intel cores before about 2019"),
                ("[[mds]]", "Microarchitectural Data Sampling: RIDL, Fallout, ZombieLoad (2019): leftovers in the core's internal buffers", "Intel cores before about 2019"),
                ("[[taa|tsx_async_abort]]", "TSX Asynchronous Abort (2019): the same leftovers, through aborted TSX transactions", "Intel cores with TSX"),
                ("[[itlb-multihit|itlb_multihit]]", "A virtual machine can make the host processor stop with a machine check by changing page sizes (2019)", "Intel cores; matters only to hosts running VMs with KVM"),
                ("[[srbds]]", "Special Register Buffer Data Sampling, CrossTalk (2020): random numbers from `rdrand` leak to other cores", "Some Intel client cores"),
                ("[[mmio-stale-data|mmio_stale_data]]", "Stale data from memory-mapped device access (2022)", "Intel; matters mostly to VMs with devices passed through"),
                ("[[retbleed]]", "Retbleed (2022): `ret` predicted like an indirect jump, getting round retpolines", "Intel around Skylake, AMD Zen 1 and 2"),
                ("[[downfall|gather_data_sampling]]", "Downfall (2023): AVX gather instructions leak vector-register data of other programs on the core", "Intel 6th to 11th generation"),
                ("[[srso|spec_rstack_overflow]]", "Inception, Speculative Return Stack Overflow (2023): the return predictor poisoned", "AMD Zen 1 to 4"),
                ("[[rfds|reg_file_data_sampling]]", "Register File Data Sampling (2024): stale register contents", "Intel Atom cores, also the E-cores of hybrid chips"),
                ("[[ghostwrite]]", "GhostWrite (2024): vector store instructions write physical memory directly, past every protection - a design bug, not speculation", "RISC-V: T-Head XuanTie C910 and C920"),
                ("[[its|indirect_target_selection]]", "Indirect Target Selection (2025): indirect jumps and returns predicted from the wrong place", "Some Intel cores of about 2019-2021"),
                ("[[tsa]]", "Transient Scheduler Attacks (2025): timing of the instruction scheduler leaks data", "AMD Zen 3 and 4"),
                ("[[vmscape]]", "VMScape (2025): a virtual machine poisons the branch predictor to attack the host's hypervisor program, such as [[qemu|QEMU]]", "AMD Zen and many Intel cores"),
                ("[[old-microcode|old_microcode]]", "Not an attack: Vulnerable when the processor's [[microcode]] is older than the newest the kernel knows", "Intel"),
            ],
        }),
    },
    SecTopic {
        slug: "pentest-frameworks",
        title: "Pentest frameworks",
        summary: "Frameworks that attack applications and devices, and the traces some leave in a server's logs.",
        info: "Seven pentest frameworks - OpenHack, bountyforge, Pentest-Swarm-AI, pentest-ai, pentestkit, Strix and ARTEX - and the headers, User-Agents, paths and strings by which their requests can be recognised; and four established frameworks packaged in Kali Linux: Metasploit, BeEF, RouterSploit and Commix.",
        body: "A pentest framework attacks an application the way an intruder would, automatically and often driven by an AI model, to find its holes before someone else does. Run without permission, it is simply an attack. Each of these frameworks leaves traces in what it sends - a header, a User-Agent, a path, a fixed string - by which a defender can recognise it in the logs. A tile per framework below lists them, with when each appears. The list comes from one overview (December 2026) and is not checked here against the frameworks themselves; a User-Agent or header is easy to change, so a missing trace proves nothing.\n\nOn Linux the web server's access log is where most of them show: nginx writes `/var/log/nginx/access.log` on every distribution; Apache writes `/var/log/apache2/access.log` on Debian and Ubuntu, `/var/log/httpd/access_log` on Fedora and RHEL, `/var/log/apache2/access_log` on openSUSE and Arch; a service that logs to the journal is read with `journalctl -u <service>`. An access log normally records the User-Agent but not other request headers, so a header indicator needs a log format that includes it. A search such as `grep -E 'ph4-[0-9a-f]{10}|BountyForge|x-ps-reflect' access.log` finds several at once.\n\nThe four tiles marked (Kali) are older, established frameworks, packaged in Kali Linux, a Debian-based distribution made for security testing: Metasploit for exploitation in general, BeEF for attacks through a web browser, RouterSploit for routers and other embedded devices, Commix for command injection in web applications. Their tiles say what each does; they list no traces.",
        subs: &[
            PF_OPENHACK, PF_BOUNTYFORGE, PF_SWARM, PF_PENTEST_AI, PF_PENTESTKIT, PF_STRIX, PF_ARTEX,
            PF_METASPLOIT, PF_BEEF, PF_ROUTERSPLOIT, PF_COMMIX,
        ],
        table: None,
    },
];

/// The Privilege levels tile on Windows' Kernel and user mode page.
const WIN_PRIVILEGE_LEVELS: SecSub = SecSub {
    slug: "privilege-levels",
    title: "Privilege levels",
    summary: "What Windows runs in ring 0 and ring 3, how a program crosses, what it gets for trying ring-0 instructions, and Hyper-V and virtual trust levels above the kernel.",
    info: "Windows' privilege levels - rings 0 and 3 on x86-64, EL0 and EL1 on Arm - and why NT uses only two, ntoskrnl, drivers and IRQL, the path from ntdll through syscall, the exceptions for privileged instructions, Hyper-V, VBS and virtual trust levels, Windows on Arm, and seeing the ring in WinDbg or x64dbg.",
    body: "Windows uses the same processor privilege levels as Linux - called [[rings]] on x86-64, [[exception-levels|exception levels]] on Arm64 - and Microsoft's documentation names the two sides [[user-mode|kernel mode and user mode]]. On x86-64, the kernel, the [[hal|hardware abstraction layer]] and the [[kernel-driver|drivers]] run in [[user-mode|ring 0]]; programs, services and the [[windows-subsystem|Windows subsystem]] run in ring 3. Rings 1 and 2 stay unused - not only because [[paging]] knows just user and supervisor pages, but because [[windows-nt|Windows NT]] was designed in 1988 to run on MIPS, Alpha and PowerPC too, which offered two levels. Every Windows since is NT.\n\nWhat lives in ring 0: [[ntoskrnl|ntoskrnl.exe]] - the kernel and executive, with the [[ntoskrnl|scheduler, memory manager and I/O manager]] - [[hal|hal.dll]], and every [[kernel-driver|kernel-mode driver]], from file systems to network cards; all must be signed ([[driver-signing|driver signing]]). Inside ring 0 Windows adds a software ordering of its own, [[irql|IRQL]], which decides what may interrupt what. Some drivers now run in ring 3 instead ([[umdf|user-mode drivers]]), so their crashes do not take the system down.\n\nThe way in is the same instruction as on Linux, [[syscall-instr|syscall]], but programs never use it themselves: they call [[kernel32|kernel32.dll]], which calls [[ntdll|ntdll.dll]], which puts the system call number in [[x86-parts|eax]] and runs `syscall`. The processor jumps to [[kisystemcall64|KiSystemCall64]], whose address Windows put in the [[kisystemcall64|LSTAR]] [[msr|model-specific register]] at boot. Interrupts and exceptions enter through the [[idt|IDT]], and [[iretq]] or [[syscall-instr|sysret]] return to ring 3.\n\nA ring-0 instruction in a program - [[privileged-instr|hlt, cli, rdmsr]] - raises a [[gpf|general protection fault]], which Windows reports to the program as a [[privileged-exception|privileged instruction]] exception, `C0000096`; touching memory it may not gives an [[access-violation|access violation]], `C0000005`. `in` and `out` to device ports ([[port-io|port I/O]]) are refused in ring 3 as well.\n\nAbove the kernel, Windows increasingly uses the levels below ring 0. With [[hyper-v|Hyper-V]] on - which [[wsl2|WSL 2]], [[windows-sandbox|Windows Sandbox]] and [[vtl|virtualization-based security]] switch on - [[hyper-v|Hyper-V]] runs in [[vmx|VMX root mode]], ring -1, and Windows itself becomes its first guest. [[vtl|VBS]] then splits the machine into [[vtl|virtual trust levels]]: normal Windows in [[vtl|VTL0]], a small secure kernel in [[vtl|VTL1]], each with its own ring 0 and ring 3, and VTL0's kernel unable to read VTL1's memory. [[smm|System Management Mode]] and the [[intel-me|Intel ME or AMD PSP]] sit below, as on any PC.\n\nWindows on Arm uses AArch64's [[exception-levels|exception levels]] the same way: programs at [[exception-levels|EL0]], the kernel at [[exception-levels|EL1]], Hyper-V at [[exception-levels|EL2]]. 32-bit x86 programs on 64-bit Windows ([[wow64|WOW64]]) also run in ring 3, through a 32-bit [[x86-seg|code segment]].\n\nHow to see it: in [[windbg|WinDbg]] or [[x64dbg]], the register window shows [[x86-seg|cs]]: `0033` for a 64-bit program, `0023` for a 32-bit one under WOW64, `0010` in the kernel - the lowest two bits are the ring, 3 or 0. A program can read it itself with `mov ax, cs` and `and eax, 3`, and gets 3 ([[cpl|CPL]]). [[msinfo32]] shows under System Summary whether virtualization-based security is running.",
    table: None,
};

/// The User-mode and system registers tile on Windows' Kernel and user mode page.
const WIN_REGISTERS: SecSub = SecSub {
    slug: "registers",
    title: "User-mode and system registers",
    summary: "Which registers a Windows program may use and which only the kernel may touch, on x86-64 and Arm64 - and how every thread gets registers of its own although a core has only one set.",
    info: "A core's one set of registers shared by all threads through the context switch, the CONTEXT structure that holds a waiting thread's registers, the user-mode registers a program may use, the system registers only ntoskrnl and drivers may use, and what Windows does when a program tries.",
    body: "A core has one set of registers, and every thread that runs on it uses that same set, one after the other. Windows schedules threads, not programs: at every [[context-switch|context switch]] the kernel ([[ntoskrnl]]) stores the registers of the thread that stops in memory and loads those of the next one. So a thread's \"own registers\" are its own register contents - in the registers while it runs, parked in kernel memory while it waits. A debugger sees the parked copy as a `CONTEXT` structure, through `GetThreadContext` and `SetThreadContext`; that is what [[x64dbg]] and [[windbg|WinDbg]] show in their register windows.\n\nThe register set has two parts. The [[user-registers|user-mode registers]] - the [[general-registers|general registers]], stack pointer, instruction pointer, the flags a calculation sets, the [[vector-registers|floating-point and vector registers]] - hold only the program's own data, so a program may use them freely. The [[user-registers|system registers]] steer the whole machine: which [[page-table|page table]] is active, where interrupts and system calls jump, whether interrupts are on. Only [[user-mode|kernel mode]] - ntoskrnl, the [[hal|HAL]] and [[kernel-driver|drivers]] - may touch them.\n\nA program that tries anyway - `mov cr3, rax`, `rdmsr`, `cli` on x86-64, `msr ttbr0_el1, x0` on Arm64 - makes the processor refuse; Windows raises a [[privileged-exception|privileged-instruction]] or illegal-instruction exception in the program, which ends it unless it handles the exception itself.\n\nWindows gives each thread a block of its own, the TEB, and keeps its address in a register a program may read: [[fs-gs|gs]] on x86-64 (`gs:[0x30]` is the TEB itself), [[fs-gs|fs]] for 32-bit programs under [[wow64|WOW64]], `x18` on Arm64 - which is why Arm64 code for Windows must never use `x18` for anything else.\n\nThe memory half works the same way: a program's memory is what its page table maps. Any other address does not exist for it, and touching one ends in an [[access-violation|access violation]].",
    table: Some(SecTable {
        head: ["Family", "A program may use", "Only the kernel may use"],
        rows: &[
        ("x86-64", "[[rax]] … [[r8-r15|r15]], [[rsp]], [[rip]] (by jumping), [[rflags]] except IF and IOPL, [[xmm]]/[[ymm]]/[[zmm]], [[x86-k|k0-k7]], [[x87]]; [[fs-gs|gs]] points to the TEB", "`cr0`, `cr2`, `cr3` (page table), `cr4`, `cr8` (the [[irql|IRQL]]); the [[msr|model-specific registers]]; `gdtr`, `idtr` ([[idt|interrupt table]]), `tr`; debug registers `dr0`-`dr7` (a debugger sets them through `SetThreadContext`, the kernel writes them)"),
        ("x86 (32-bit programs, [[wow64|WOW64]])", "[[i386-gp|eax … edi]], [[i386-esp|esp]], [[i386-eip|eip]], eflags except IF and IOPL, [[x87]], [[xmm]]; [[fs-gs|fs]] points to the TEB", "none of its own: the processor runs in 64-bit mode underneath, with the x86-64 system registers"),
        ("Arm64", "[[a64-x|x0-x30]] (`x18` reserved for the TEB), [[a64-sp|sp]], [[pc]], the NZCV flags of [[pstate]], [[a64-v|v0-v31]], `fpcr`/`fpsr`", "the `_EL1` system registers: `ttbr0_el1`/`ttbr1_el1` (page tables), `tcr_el1`, `sctlr_el1`, `vbar_el1` (exception table); `_EL2` registers belong to [[hyper-v|Hyper-V]]"),
    ],
    }),
};

static WINDOWS_TOPICS: [SecTopic; 6] = [
    SecTopic {
        slug: "kernel-user",
        title: "Kernel and user mode",
        summary: "The same processor line as on Linux; Windows programs cross it through system libraries, not system calls of their own.",
        info: "Rings and exception levels under Windows, why a program calls ntdll instead of making system calls, and drivers as the kernel's soft spot.",
        body: "Windows uses the processor's [[user-mode|privilege levels]] as Linux does: the kernel and drivers in [[user-mode|ring 0]] (EL1 on Arm), programs in ring 3 (EL0). A program cannot touch devices, page tables or [[user-registers|system registers]] itself.\n\nThe [[windows-crossing|crossing]] differs. Windows does make system calls - `syscall` on x86-64 - but their numbers change between Windows versions, so a program never makes them itself. It calls functions in [[kernel32|kernel32.dll]], which call [[ntdll|ntdll.dll]], which makes the system call. In assembly: `call ExitProcess`, never a raw `syscall`.\n\nDrivers run in the kernel, so a bad or malicious driver has every right. Windows 10 and 11 load [[driver-signing|only signed drivers]], and keep a block list of known vulnerable ones. [[hvci|Memory integrity]] ([[hvci|HVCI]], under [[windows-security|Windows Security, Device security, Core isolation]]) goes further: Hyper-V checks kernel code pages, so even the kernel cannot make a page writable and executable.",
        subs: &[WIN_PRIVILEGE_LEVELS, WIN_REGISTERS],
        table: None,
    },
    SecTopic {
        slug: "accounts-uac",
        title: "Accounts, UAC and integrity levels",
        summary: "Even an administrator runs programs without administrator rights until asked - that is UAC.",
        info: "Standard and administrator accounts, User Account Control, integrity levels, and why installing WSL needs an elevated PowerShell.",
        body: "Every process runs with a [[token]]: which user, which groups, which privileges. Files and other objects carry [[acl|access control lists]] saying who may do what. A standard account cannot change the system; an administrator can.\n\n[[uac|User Account Control]] (UAC) means an administrator's programs still start with a standard token. When one needs more - an installer, `wsl --install` - Windows asks, on a separate secure desktop, and only then starts it elevated. Programs and their windows also carry an [[integrity-level|integrity level]], low, medium or high: a lower one may not write to or send messages into a higher one. A browser runs its web content at low.\n\nIn PowerShell, [[whoami|whoami /groups]] shows your token and its integrity level. Sysinternals' [[process-explorer|Process Explorer]] shows every process's level.",
        subs: &[],
        table: None,
    },
    SecTopic {
        slug: "dep",
        title: "DEP - data execution prevention",
        summary: "Memory is executable only where a program says so: the Windows name for W^X.",
        info: "Page protections, DEP, VirtualProtect, and how the sections of a program you assemble get their rights.",
        body: "Windows checks the same no-execute bit as Linux and calls it DEP. Every 64-bit program has it, always. A program's sections get their rights from the linker: `.text` execute and read, `.data` read and write, `.rdata` read only. A [[store]] into `.text` or a jump into `.data` ends the program with an [[access-violation|access violation]], exception `C0000005`.\n\nCode made at run time goes into memory from [[virtualalloc|VirtualAlloc]] with `PAGE_READWRITE`, and is then switched with [[mprotect|VirtualProtect]] to `PAGE_EXECUTE_READ` - the same two steps as `mprotect` on Linux. Asking for `PAGE_EXECUTE_READWRITE` still works for ordinary programs, but [[acg|Arbitrary Code Guard]], an option browsers turn on, forbids it.\n\n[[dumpbin|dumpbin /headers prog.exe]] (Visual Studio) lists the sections with their rights; [[msvc-security|link /NXCOMPAT]] marks a program as DEP-compatible, which every 64-bit program is anyway.",
        subs: &[],
        table: None,
    },
    SecTopic {
        slug: "aslr",
        title: "Address space layout randomization",
        summary: "Programs, DLLs, stacks and heaps at random addresses; on Windows the program's own base moves once per boot.",
        info: "ASLR on Windows, the linker options that allow it, high-entropy ASLR, and why position-independent code matters for a program you assemble.",
        body: "Windows randomizes where programs, DLLs, stacks and heaps land. A program or DLL gets a random base address chosen once per boot and shared by every process that loads it, so its code can be shared in RAM; stacks and heaps change per process.\n\nA program takes part if it is linked with [[msvc-security|/DYNAMICBASE]], the default in Visual Studio's linker for years, and keeps relocation information so Windows can move it. [[msvc-security|/HIGHENTROPYVA]] lets 64-bit programs use the whole 64-bit range for more randomness. In assembly, x86-64 code that addresses its data [[rip-relative|relative to rip]] - `lea rcx, [rel msg]` in NASM, `[rip + msg]` in GNU as - moves without fixing up; absolute addresses need relocations.\n\nWindows Security, App and browser control, [[exploit-protection|Exploit protection]], lists [[aslr-settings|ASLR's settings]], system-wide and per program.",
        subs: &[],
        table: None,
    },
    SecTopic {
        slug: "stack-protection",
        title: "Stack and control-flow protection",
        summary: "/GS cookies, Control Flow Guard and hardware shadow stacks: guarding returns and indirect calls.",
        info: "Security cookies, Control Flow Guard, CET shadow stacks on Windows, and structured exception handling, from the view of a program you write.",
        body: "[[msvc-security|Microsoft's compiler]] puts a [[canary|security cookie]] before the [[return-address|return address]] of functions with buffers ([[msvc-security|/GS]], on by default) and checks it before returning, as Linux compilers do with [[canary|canaries]].\n\n[[cfg|Control Flow Guard]] (`/guard:cf`) checks every [[jump|indirect call]]: the compiler inserts a check that the target is a function start the program declared, from a table the linker builds. [[hw-stack-protection|Hardware-enforced stack protection]] uses Intel [[cet|CET]] and AMD's equivalent [[shadow-stack|shadow stack]], on Windows 11 and 10 on recent processors, for programs linked with `/CETCOMPAT`: every `ret` is compared with a protected copy of the [[return-address|return address]].\n\nOn x86-64, [[seh|exception handling]] needs [[unwind|unwind tables]] the linker gets from the compiler or, in [[masm|MASM]], from [[proc|PROC FRAME]] and `.endprolog`: hand-written functions without them cannot be unwound through when an exception passes. None of these protections is added to code you write by hand unless you ask for it.",
        subs: &[],
        table: None,
    },
    SecTopic {
        slug: "defender",
        title: "Defender, SmartScreen and signing",
        summary: "Windows checks a new .exe before it runs - and a tiny program you just assembled can look suspicious.",
        info: "Microsoft Defender, SmartScreen and the Mark of the Web, code signing, and what to do when your own freshly built program is blocked.",
        body: "[[defender|Microsoft Defender]] scans programs when they are written and started. A small .exe built from assembly - no icon, no version information, unusual code - is sometimes flagged as a threat although it is harmless. Windows Security, Protection history shows what was blocked; a folder for your own builds can be excluded under Virus & threat protection settings.\n\n[[smartscreen|SmartScreen]] checks programs that came from the internet, which Windows marks with a hidden note on the file (the [[motw|Mark of the Web]]): an unsigned program nobody has run before gets a blue warning. A program you assembled yourself on the same machine carries no such mark and is not stopped by SmartScreen.\n\n[[code-signing|Code signing]] attaches a certificate to a program (`signtool sign`); signed programs from a known publisher pass these checks more easily, and drivers must be signed. [[smart-app-control|Smart App Control]], on new Windows 11 installations, may refuse unsigned programs altogether.",
        subs: &[],
        table: None,
    },
];

#[component]
pub fn SecSystemPage(system: String) -> Element {
    let Some(sys) = SYSTEMS.iter().find(|s| s.slug == system) else {
        return rsx! { PageNotFound { segments: vec!["sec".into(), system] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                "Security / {sys.title}"
                if !sys.tools.is_empty() {
                    " · "
                    Link {
                        class: "link link-primary link-hover",
                        to: Route::SecToolsPage {
                            system: sys.slug.to_string(),
                        },
                        "Tools"
                    }
                }
            }
            h1 { class: "text-2xl font-semibold", "Security on {sys.title}" }
            p { class: NOTE_CLASS, "{sys.intro}" }
            TileGrid {
                for t in sys.topics.iter() {
                    Tile {
                        key: "{t.slug}",
                        title: t.title,
                        info: plain(t.info),
                        to: Route::SecTopicPage {
                            system: sys.slug.to_string(),
                            topic: t.slug.to_string(),
                        },
                        RichText { class: "text-base-content/70", text: t.summary }
                    }
                }
            }
        }
    }
}

/// A system's Tools page: the programs its security pages use, with their
/// packages and what does the same on Windows.
#[component]
pub fn SecToolsPage(system: String) -> Element {
    let Some(sys) = SYSTEMS
        .iter()
        .find(|s| s.slug == system && !s.tools.is_empty())
    else {
        return rsx! { PageNotFound { segments: vec!["sec".into(), system, "tools".into()] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                "Security / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::SecSystemPage {
                        system: sys.slug.to_string(),
                    },
                    "{sys.title}"
                }
                " / Tools"
                if !sys.apps.is_empty() {
                    " · "
                    Link {
                        class: "link link-primary link-hover",
                        to: Route::SecAppsPage {
                            system: sys.slug.to_string(),
                        },
                        "Apps"
                    }
                }
            }
            h1 { class: "text-2xl font-semibold", "Security tools on {sys.title}" }
            p { class: NOTE_CLASS,
                "The programs the {sys.title} security pages use to look at a program or the system: what each shows, its package per distribution, and what does the same on Windows. Each name opens its explanation."
            }
            div { class: "overflow-x-auto",
                table { class: "table table-sm",
                    thead {
                        tr {
                            th { class: "text-sm", "Tool" }
                            th { class: "text-sm", "What it shows" }
                            th { class: "text-sm", "Package" }
                            th { class: "text-sm", "On Windows" }
                        }
                    }
                    tbody {
                        for t in sys.tools.iter() {
                            tr { key: "{t.name}",
                                td { class: "align-top font-semibold",
                                    RichText { text: t.name }
                                }
                                td { class: "align-top",
                                    RichText { text: t.what }
                                }
                                td { class: "align-top",
                                    RichText { text: t.package }
                                }
                                td { class: "align-top",
                                    RichText { text: t.windows }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A system's Apps page: a tile per app, each opening its own page.
#[component]
pub fn SecAppsPage(system: String) -> Element {
    let Some(sys) = SYSTEMS
        .iter()
        .find(|s| s.slug == system && !s.apps.is_empty())
    else {
        return rsx! { PageNotFound { segments: vec!["sec".into(), system, "apps".into()] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                "Security / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::SecSystemPage {
                        system: sys.slug.to_string(),
                    },
                    "{sys.title}"
                }
                " / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::SecToolsPage {
                        system: sys.slug.to_string(),
                    },
                    "Tools"
                }
                " / Apps"
            }
            h1 { class: "text-2xl font-semibold", "Security apps on {sys.title}" }
            p { class: NOTE_CLASS,
                "Larger programs for security work than the tools: each tile opens a page on what the app does and how to install it and make it work."
            }
            TileGrid {
                for a in sys.apps.iter() {
                    Tile {
                        key: "{a.slug}",
                        title: a.title,
                        info: plain(a.info),
                        to: Route::SecAppPage {
                            system: sys.slug.to_string(),
                            app: a.slug.to_string(),
                        },
                        RichText { class: "text-base-content/70", text: a.summary }
                    }
                }
            }
        }
    }
}

/// An app's page: a tile per part, each opening its own page - for now
/// Install.
#[component]
pub fn SecAppPage(system: String, app: String) -> Element {
    let found = SYSTEMS
        .iter()
        .find(|s| s.slug == system)
        .and_then(|s| s.apps.iter().find(|a| a.slug == app).map(|a| (s, a)));
    let Some((sys, a)) = found else {
        return rsx! { PageNotFound { segments: vec!["sec".into(), system, "apps".into(), app] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            AppCrumbs { system: sys.slug, system_title: sys.title, app: a.slug, app_title: a.title, install: false }
            h1 { class: "text-2xl font-semibold", "{a.title}" }
            RichText { class: "text-base-content/70", text: a.summary }
            TileGrid {
                Tile {
                    title: "Install",
                    info: format!("How to get {}, what it needs to run, and how to start it, per system.", a.title),
                    to: Route::SecAppInstallPage {
                        system: sys.slug.to_string(),
                        app: a.slug.to_string(),
                    },
                    RichText { class: "text-base-content/70", text: a.install_summary }
                }
            }
        }
    }
}

/// An app's install page: the link to where it lives, then the steps in
/// newspaper columns.
#[component]
pub fn SecAppInstallPage(system: String, app: String) -> Element {
    let found = SYSTEMS
        .iter()
        .find(|s| s.slug == system)
        .and_then(|s| s.apps.iter().find(|a| a.slug == app).map(|a| (s, a)));
    let Some((sys, a)) = found else {
        return rsx! {
            PageNotFound { segments: vec!["sec".into(), system, "apps".into(), app, "install".into()] }
        };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            AppCrumbs { system: sys.slug, system_title: sys.title, app: a.slug, app_title: a.title, install: true }
            h1 { class: "text-2xl font-semibold", "Install {a.title}" }
            RichText { class: "text-base-content/70", text: a.install_summary }
            p { class: NOTE_CLASS,
                "Source and documentation: "
                a {
                    class: "link link-primary link-hover font-mono",
                    href: a.url,
                    target: "_blank",
                    rel: "noopener noreferrer",
                    "{a.url}"
                }
            }
            div { class: "gap-8 md:columns-2 xl:columns-3",
                for (head , body) in a.install.iter() {
                    section { key: "{head}", class: "mb-6",
                        h2 { class: "mb-2 break-after-avoid text-lg font-semibold", "{head}" }
                        RichText { text: *body }
                    }
                }
            }
        }
    }
}

/// The breadcrumb of an app's pages: Security / system / Tools / Apps /
/// the app, which is a link on its install page.
#[component]
fn AppCrumbs(
    system: &'static str,
    system_title: &'static str,
    app: &'static str,
    app_title: &'static str,
    install: bool,
) -> Element {
    rsx! {
        div { class: "text-sm",
            "Security / "
            Link {
                class: "link link-primary link-hover",
                to: Route::SecSystemPage {
                    system: system.to_string(),
                },
                "{system_title}"
            }
            " / "
            Link {
                class: "link link-primary link-hover",
                to: Route::SecToolsPage {
                    system: system.to_string(),
                },
                "Tools"
            }
            " / "
            Link {
                class: "link link-primary link-hover",
                to: Route::SecAppsPage {
                    system: system.to_string(),
                },
                "Apps"
            }
            " / "
            if install {
                Link {
                    class: "link link-primary link-hover",
                    to: Route::SecAppPage {
                        system: system.to_string(),
                        app: app.to_string(),
                    },
                    "{app_title}"
                }
                " / Install"
            } else {
                "{app_title}"
            }
        }
    }
}

#[component]
pub fn SecTopicPage(system: String, topic: String) -> Element {
    let found = SYSTEMS
        .iter()
        .find(|s| s.slug == system)
        .and_then(|s| s.topics.iter().find(|t| t.slug == topic).map(|t| (s, t)));
    let Some((sys, t)) = found else {
        return rsx! { PageNotFound { segments: vec!["sec".into(), system, topic] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                "Security / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::SecSystemPage {
                        system: sys.slug.to_string(),
                    },
                    "{sys.title}"
                }
                " / {t.title}"
            }
            h1 { class: "text-2xl font-semibold", "{t.title}" }
            RichText { class: "text-base-content/70", text: t.summary }
            div { class: "gap-8 md:columns-2 xl:columns-3", RichText { text: t.body } }
            if let Some(tab) = &t.table {
                RowTable { head: tab.head, rows: tab.rows }
            }
            if !t.subs.is_empty() {
                TileGrid {
                    for sub in t.subs.iter() {
                        Tile {
                            key: "{sub.slug}",
                            title: sub.title,
                            info: plain(sub.info),
                            to: Route::SecSubPage {
                                system: sys.slug.to_string(),
                                topic: t.slug.to_string(),
                                sub: sub.slug.to_string(),
                            },
                            RichText { class: "text-base-content/70", text: sub.summary }
                        }
                    }
                }
            }
        }
    }
}

/// A subtopic's own page (/sec/:system/:topic/:sub).
#[component]
pub fn SecSubPage(system: String, topic: String, sub: String) -> Element {
    let found = SYSTEMS.iter().find(|s| s.slug == system).and_then(|s| {
        s.topics
            .iter()
            .find(|t| t.slug == topic)
            .and_then(|t| t.subs.iter().find(|x| x.slug == sub).map(|x| (s, t, x)))
    });
    let Some((sys, t, x)) = found else {
        return rsx! { PageNotFound { segments: vec!["sec".into(), system, topic, sub] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                "Security / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::SecSystemPage {
                        system: sys.slug.to_string(),
                    },
                    "{sys.title}"
                }
                " / "
                Link {
                    class: "link link-primary link-hover",
                    to: Route::SecTopicPage {
                        system: sys.slug.to_string(),
                        topic: t.slug.to_string(),
                    },
                    "{t.title}"
                }
                " / {x.title}"
            }
            h1 { class: "text-2xl font-semibold", "{x.title}" }
            RichText { class: "text-base-content/70", text: x.summary }
            div { class: "gap-8 md:columns-2 xl:columns-3", RichText { text: x.body } }
            if let Some(tab) = &x.table {
                RowTable { head: tab.head, rows: tab.rows }
            }
        }
    }
}

/// A three-column table of RichText cells, under a topic's or subtopic's body.
#[component]
fn RowTable(
    head: [&'static str; 3],
    rows: &'static [(&'static str, &'static str, &'static str)],
) -> Element {
    rsx! {
        div { class: "overflow-x-auto",
            table { class: "table table-sm",
                thead {
                    tr {
                        for h in head {
                            th { key: "{h}", class: "text-sm", "{h}" }
                        }
                    }
                }
                tbody {
                    for (a , b , c) in rows.iter() {
                        tr { key: "{a}",
                            td { class: "align-top font-semibold",
                                RichText { text: *a }
                            }
                            td { class: "align-top",
                                RichText { text: *b }
                            }
                            td { class: "align-top",
                                RichText { text: *c }
                            }
                        }
                    }
                }
            }
        }
    }
}

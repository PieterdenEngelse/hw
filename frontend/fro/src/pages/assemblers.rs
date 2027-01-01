//! Assemblers: the programs that turn assembly text into machine code. The
//! Assem page's Assemblers tile opens /assem/assemblers, a tile per
//! assembler; each title opens /assem/assemblers/:name with its text.
use crate::app::Route;
use crate::components::{plain, RichText, Tile, TileGrid, NOTE_CLASS};
use crate::pages::asm_statements::AsmStatementsTile;
use crate::pages::PageNotFound;
use dioxus::prelude::*;
use dioxus_router::Link;

pub struct Assembler {
    slug: &'static str,
    title: &'static str,
    summary: &'static str,
    info: &'static str,
    /// The assembler's page, RichText: paragraphs split on a blank line.
    body: &'static str,
}

pub const INFO: &str = "An assembler is a program that turns assembly language - text with one instruction or directive per line - into machine code for one instruction set architecture (ISA), written to an object file that a linker then makes into a program.\n\nThe ISA decides which instructions exist; the assembler decides how they are written: syntax, directives, macros. NASM, GAS (GNU as) and MASM are three common ones, each with its own page.";

pub const SUMMARY: &str =
    "The programs that turn assembly text into machine code: NASM, GAS (GNU as) and MASM.";

pub static ASSEMBLERS: [Assembler; 3] = [
    Assembler {
        slug: "nasm",
        title: "NASM",
        summary: "The Netwide Assembler: free, x86 and x86-64 only, Intel syntax, on Linux, Windows and macOS.",
        info: "NASM, the Netwide Assembler: a free, open-source assembler for x86 and x86-64 with its own clean Intel syntax.",
        body: "NASM, the Netwide Assembler, is a free, open-source assembler (BSD licence) for x86: 16-, 32- and 64-bit code. It was started in 1996 by Simon Tatham and Julian Hall and runs on Linux, Windows and macOS alike.\n\nIt only knows x86 and x86-64; for AArch64 or any other ISA you need another assembler.\n\nSyntax: Intel order (destination first: `mov rax, 1`), in NASM's own plain form. A memory operand is in square brackets, its size a bare word: `mov dword [rbx], 1` - no `ptr` as in MASM. A name without brackets is its address, with brackets its contents. Comments start with `;`, sections with `section .text`, an exported name with `global _start`, a name from another file with `extern`.\n\nMacros: a preprocessor of its own, with `%define`, `%macro` ... `%endmacro`, `%include` and `%if`.\n\nOutput: chosen with `-f`: `elf64` for Linux, `win64` for Windows (COFF), `macho64` for macOS, and `bin` for raw machine code without any file format (boot sectors, firmware). NASM does not link; except with `-f bin`, a linker makes the program.\n\nLinux: `nasm -f elf64 hello.asm -o hello.o`, then `ld hello.o -o hello`. Windows: `nasm -f win64 hello.asm -o hello.obj`, then Microsoft's `link hello.obj /subsystem:console /entry:main kernel32.lib` (from Visual Studio), or `ld`/`gcc` from MSYS2.\n\nGetting it: Debian and Ubuntu `apt install nasm`, Fedora and RHEL `dnf install nasm`, Arch `pacman -S nasm`, openSUSE `zypper install nasm`, NixOS the package `nasm`. Windows: the installer from nasm.us, `winget install NASM.NASM`, or in MSYS2 `pacman -S nasm`.\n\nYASM is an older rewrite of NASM that accepts the same syntax.",
    },
    Assembler {
        slug: "gas",
        title: "GAS",
        summary: "The GNU Assembler (as): part of binutils, nearly every ISA, AT&T syntax by default; the one GCC uses.",
        info: "GAS, the GNU Assembler, run as `as`: part of GNU binutils, used by GCC, for almost every ISA. AT&T or Intel syntax on x86.",
        body: "GAS, the GNU Assembler, is the program [[as]] from [[binutils|GNU binutils]] ([[gpl|GPL]] licence), the package that also holds the linker [[ld]] and tools such as [[objdump]]. [[gcc|GCC]] uses it: the compiler writes assembly text and `as` assembles it. The courses in this app use GNU as, for both [[isa|ISAs]].\n\nISAs: nearly all - [[isa-x86|x86 and x86-64]], [[isa-arm|ARM and AArch64]], [[isa-riscv|RISC-V]], [[isa-mips|MIPS]], [[isa-power|POWER]], [[isa-s390|s390]] and many more. Each build handles one target, so assembling for another ISA takes a [[cross-binutils|cross build]], named after the target: [[gas-cross-name|aarch64-linux-gnu-as]] on an x86-64 machine.\n\nSyntax on x86: [[att-syntax|AT&T]] by default, the opposite order of [[intel-syntax|Intel's]]: source first, [[att-percent|%]] before registers, [[att-dollar|$]] before numbers, [[att-suffix|the size as a letter]] on the mnemonic - [[att-syntax|movl $1, %eax]] is Intel's [[i386-gp|mov eax, 1]]. The directive [[gas-intel-syntax|.intel_syntax noprefix]] switches to Intel syntax, as the x86-64 course here does. On AArch64 it uses Arm's own syntax: [[x0|mov x0, 1]].\n\n[[gas-directive|Directives]] start with a dot: [[gas-text|.text]], [[gas-data|.data]], [[gas-globl|.globl name]], [[gas-byte|.byte]], [[gas-ascii|.ascii]]. Comments: [[gas-hash-comment|#]] on x86, [[a64-comment|//]] on AArch64, [[a32-comment|@]] on 32-bit ARM, and [[c-comment|/* */]] everywhere. Macros with [[gas-macro|.macro ... .endm]]; a source file named [[gas-dot-s|.S]] (capital) goes through the [[cpp|C preprocessor]] first, so [[cpp|#include]] and [[cpp|#define]] work.\n\nOutput: an [[object-file|object file]] in the system's format - [[elf|ELF]] on Linux, [[coff|COFF]] on Windows. [[as|as hello.s -o hello.o]], then [[ld|ld hello.o -o hello]].\n\nGetting it: the package [[binutils]] on Debian and Ubuntu, Fedora and RHEL, Arch, openSUSE and NixOS - often already installed with a compiler. The AArch64 [[cross-binutils|cross build]]: Debian and Ubuntu `binutils-aarch64-linux-gnu`, Fedora `binutils-aarch64-linux-gnu`, Arch `aarch64-linux-gnu-binutils`, openSUSE `cross-aarch64-binutils`, NixOS `pkgsCross.aarch64-multiplatform.buildPackages.binutils`. Windows: [[msys2|MSYS2]] (`pacman -S mingw-w64-ucrt-x86_64-binutils`) or another [[mingw|MinGW-w64]] toolchain.\n\n[[clang|Clang]] has [[clang-as|its own built-in assembler]] that accepts the same syntax, also available as [[llvm-mc]].",
    },
    Assembler {
        slug: "masm",
        title: "MASM",
        summary: "The Microsoft Macro Assembler (ml, ml64): x86 and x64, Windows only, comes with Visual Studio.",
        info: "MASM, the Microsoft Macro Assembler: ml.exe for 32-bit x86, ml64.exe for x64. Windows only; part of Visual Studio.",
        body: "MASM, the Microsoft Macro Assembler, is Microsoft's assembler for x86, around since 1981. It comes as two programs: `ml.exe` for 32-bit x86 and `ml64.exe` for x64 (x86-64). It is proprietary but free with Visual Studio or the Visual Studio Build Tools (the \"Desktop development with C++\" workload).\n\nIt runs on Windows only and writes Windows object files (COFF `.obj`), linked with Microsoft's `link.exe`. For Arm, Microsoft has separate assemblers, `armasm` and `armasm64`, with a different syntax.\n\nSyntax: Intel order (destination first), with the size spelled out as `ptr`: `mov dword ptr [rbx], 1`. Code goes under `.code`, data under `.data`, a function between `name PROC` and `name ENDP`, and the file ends with `END`. Comments start with `;`.\n\nMacros: as the name says, a strong macro language (`MACRO` ... `ENDM`, `IF`, `REPEAT`). The 32-bit `ml` also has high-level conveniences such as `INVOKE` for calling a function with its arguments; `ml64` drops most of these, so x64 code passes arguments by hand, following the Windows x64 calling convention.\n\nUse: in the \"x64 Native Tools Command Prompt for VS\" (so the tools are on the path): `ml64 /c hello.asm`, then `link hello.obj /subsystem:console /entry:main kernel32.lib`. In Visual Studio itself, a project builds `.asm` files once \"masm\" is ticked under Build Customizations.\n\nOn Linux there is no MASM. UASM and JWasm are open-source assemblers that accept MASM syntax and run on Linux and Windows; they come from their project pages (on Arch from the AUR). Running the real `ml64` under Wine also works.",
    },
];

/// On the Assem page: title, info and summary; the assemblers are on the
/// page its title opens.
#[component]
pub fn AssemblersTile() -> Element {
    rsx! {
        Tile { title: "Assemblers", info: INFO, to: Route::AssemblersPage {},
            p { class: NOTE_CLASS, "{SUMMARY}" }
        }
    }
}

/// /assem/assemblers: a tile per assembler.
#[component]
pub fn AssemblersPage() -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / Assemblers"
            }
            h1 { class: "text-2xl font-semibold", "Assemblers" }
            div { class: "gap-8 md:columns-2", RichText { text: INFO } }
            TileGrid {
                for a in ASSEMBLERS.iter() {
                    Tile {
                        key: "{a.slug}",
                        title: a.title,
                        info: plain(a.info),
                        to: Route::AssemblerPage { name: a.slug.to_string() },
                        p { class: NOTE_CLASS, "{a.summary}" }
                    }
                }
            }
        }
    }
}

/// /assem/assemblers/:name: one assembler, its text in newspaper columns.
#[component]
pub fn AssemblerPage(name: String) -> Element {
    let Some(a) = ASSEMBLERS.iter().find(|a| a.slug == name) else {
        return rsx! { PageNotFound { segments: vec!["assem".into(), "assemblers".into(), name] } };
    };
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "text-sm",
                Link { class: "link link-primary link-hover", to: Route::Assem {}, "Assem" }
                " / "
                Link { class: "link link-primary link-hover", to: Route::AssemblersPage {}, "Assemblers" }
                " / {a.title}"
            }
            h1 { class: "text-2xl font-semibold", "{a.title}" }
            p { class: NOTE_CLASS, "{a.summary}" }
            div { class: "gap-8 md:columns-2 xl:columns-3", RichText { class: "mb-3", text: a.body } }
            TileGrid { AsmStatementsTile { slug: a.slug } }
        }
    }
}

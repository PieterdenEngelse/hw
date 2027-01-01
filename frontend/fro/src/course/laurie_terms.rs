//! Terms behind links on the Laurie exercise pages (pages/laurie.rs);
//! terms::term looks here after gas_terms.rs.
//!
//! `entry-label`: checked on 2026-12-31 with the ARMv7 binutils 2.46 and
//! qemu-arm in the dev shell - every case and message quoted was run.
use crate::course::terms::Term;

pub static LAURIE_TERMS: [Term; 1] = [Term {
    key: "entry-label",
    title: "The start label - does it have to be _start?",
    body: "No. `_start` is not special to the processor or the assembler; it is only the name `ld` looks for by default. Any label can be where the program starts, if the linker is told its name. Tried on 32-bit Arm:\n\n`.global begin` with `begin:`, linked with `ld -e begin`: it works.\n\nThe same, linked with plain `ld`: `warning: cannot find entry symbol _start; defaulting to 00010054`, and it still runs - `ld` starts at the beginning of the code, which here happens to be the right place. That works by luck, not by design.\n\n`begin:` without `.global`, linked with `ld -e begin`: the same warning, because `-e` only finds names marked `.global`; a local label is invisible to the linker.\n\n`_start` after another label: the program starts at `_start`, not at the top of the file - it need not be the first instruction.\n\nSo: any name works if it is `.global` and the program is linked with `-e name` (in a linker script: `ENTRY(name)`). With `gcc` and the C library it must be `main`, since the C runtime brings its own `_start`, which calls `main`.",
    mono: false,
}];

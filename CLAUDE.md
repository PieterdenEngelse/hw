# CLAUDE.md

Guidance for Claude Code working in this repository.

## What this is

**hw** - a web app about assembly, with beginner courses. The Assem page is
about assembly in general, **not only the courses** (pde, 2026-12-24): on top
the **Linux** and **Windows** tiles (`pages/system.rs`: assembly on each
system - system calls, tools, exit codes), below them a tile per course,
**Arm** (AArch64) and **x86-64** (Intel, AMD; route `intel`). A page or text
there is written about the subject, with the courses as one case. Each lesson has text,
an example and an exercise, both editable and run on this machine (GNU as +
ld, qemu-aarch64 for Arm, inside bubblewrap).

Layout follows `~/Projects/ldap` (and glpi-inv before it) - workspace with
`backend/`, `frontend/fro/`, `tools/`, plus `systemd/`, `docs/`, and a
`Justfile` as the one definition of every command. Stack is the same:
**axum** backend, **Dioxus 0.7** web frontend, Tailwind + daisyUI.

## Build and run

**There is no system-wide Rust on this machine.** Everything goes through
the dev shell:

```sh
nix develop --command just --list
```

| recipe | what |
|---|---|
| `just build` | backend only |
| `just gate` | font check + fmt check + tests |
| `just gate-rust` | the above plus clippy, frontend included |
| `just build-frontend` | wasm bundle via dx |
| `just dev-frontend` | dx dev server on :8299, hot reload (needs `just run`) |
| `just run` | the backend on 127.0.0.1:3400 |
| `just probe [host:port]` | GET /api/health from a running backend, bypassing the browser |
| `just install-tools` | once: the exercise tools for the installed copy, linked at `~/.local/lib/hw/tools` |
| `just install-service` | once: `~/.config/hw/env`, the user unit, enabled |
| `just deploy` | install to `~/.local/lib/hw`; restarts `hw.service` only if the backend binary changed (starts it if stopped) |

`cargo build` at the root builds **only** the backend (`default-members`).
The frontend is a wasm target.

The flake sees only files git knows - `git add -N` a new source file.

## Seeing a change

| what changed | step on :8299 |
|---|---|
| text or markup inside `rsx!` | nothing: hot reload |
| other Rust (logic, a new component, a route, a link target) | `just build-frontend`, then Ctrl+Shift+R; if a new element still does not show, press `r` in the dx serve terminal |
| anything under `frontend/fro/assets/` | `just build-frontend`, then Ctrl+Shift+R |
| a course text (`course/*.rs`) or program (`course/files/`) | `just build-frontend`, then Ctrl+Shift+R (they are `include_str!`/static data, not rsx) |
| the backend (`/api`, settings) | restart `just run`, or `just deploy` for the installed copy |
| a full reload still shows old content | restart `just dev-frontend` |

:3400, the installed copy, shows any change only after `just deploy`.

## Rules

- **The app is for Linux distributions and Windows** (pde, 2026-12-24) -
  not only this NixOS box. Before calling a change done, say for NixOS,
  other Linux (Debian/Ubuntu, Fedora/RHEL, Arch, openSUSE) and Windows how
  it works there, or why it cannot and what the page says instead. In
  code: find programs by searching (`run::find`), never a fixed
  `/run/current-system` or `/nix/store` path; build paths with
  `Path::join`; a tool a platform lacks (bwrap, qemu, a cross `as`/`ld`)
  is reported as missing, never assumed. Box-specific values are settings.
  Texts that name a program or package give its name per platform, not
  only this box's.
- **Every setting is registered in `backend/src/settings.rs`** and read
  through `settings::var`. A test fails on a stray `env::var("HW_APP…")`;
  `hw-backend print-env-template` is generated from the registry.
- **A backend that does not answer must never render as an empty result.**
  The frontend keeps "backend unreachable", "error" and "empty result" as
  distinct states.
- **Credentials come from the environment only** (`~/.config/hw/env`,
  chmod 600, which the binary loads itself; `%APPDATA%\hw\env` on Windows).
  Never a file in the repo, never anything Nix copies - store paths are
  world-readable.
- **The frontend's response types duplicate the backend's** deliberately
  (no shared crate). Every field `Option`, so drift degrades to a blank
  cell. Change the two together.
- **Text lines out horizontally, across the whole app** (pde, 2026-12-24):
  a paragraph spans the full width of its page, tile or modal - never a
  `max-w-*` cap that leaves the rest of the row empty. Several sections
  flow in newspaper columns (`md:columns-2 xl:columns-3`, as lesson pages
  do) rather than stacking down one column.
- **Modals should never scroll, if at all possible.** When the content
  does not fit, first let the modal grow, up to the whole window
  (`InfoButton { wide: true }`). Split it into tabs only if it still does
  not fit at full window size.
- **Every tile header gets an info button.**
- **Every tile shows a one-line summary of what it is** (pde, 2026-12-24),
  `NOTE_CLASS`, from a `summary` field.
- **Every tile's title is a link to its own page, which holds its content**
  (pde, 2026-12-25). The tile shows only title, info button and summary;
  the body text goes on the page the title opens (`DistroGrid` with
  `link` and `pages/entry.rs`; `pages/registers.rs` with
  `/registers/:family`). A new tile gets its page when it is made; after
  touching a page, check every tile on it, other sessions' too. Only pde's
  explicit word makes an exception.
  **The same holds for every headed section of an overview page**
  (pde, 2026-12-26), tile or not: its heading links to its own page with
  the content, and the overview shows heading and one-line summary
  (`TOPICS` and `/registers/about/:topic` in `pages/registers.rs`).
  **What decides it is what the page holds, not how deep it is**
  (pde, 2026-12-26): a page that gathers several separate topics - at any
  level, also a page a tile opened - shows a tile per topic, each opening
  its own page (`pages/processor.rs`: `/processor/chip` with Chip and
  package, Core clusters and NUMA). A page that is one topic in parts - a
  lesson, a register family, a variant - keeps its parts inline.
- **Paragraphs are always visibly apart** (pde, 2026-12-28), on pages,
  tiles and modals alike: a text written in paragraphs never renders as
  one block. `RichText` puts `mt-3` before every paragraph but the first
  itself, so a caller needs no class for it; any other place that shows
  text with blank lines (a new component, a table cell, a raw `p`) splits
  and spaces it the same way.
- **Font floors:** nothing under 12px; a sentence is `text-sm` (14px,
  `NOTE_CLASS`), `text-xs` only for `font-mono` and one-line labels.
  `just check-fonts` enforces the simple cases.
- **Every course program is tested.** Lesson texts are in
  `frontend/fro/src/course/{arm,intel}.rs`, programs in
  `course/files/<course>/NN-slug{,.ex,.sol}.s`. An example or solution
  carries `/* expect-exit: N */` and/or `/* expect-out: text */`;
  `backend/tests/courses.rs` runs every file through the real runner (an
  exercise starter must at least build). A new or changed program passes
  `cargo test` in the dev shell before it is reported.
- **Every lesson has a Linux and a Windows version** (pde, 2026-12-30).
  The Windows programs are in `course/files/<course>/windows/` with the
  same names (a test fails on a missing one) and call `kernel32.dll`
  (`ExitProcess`, `GetStdHandle`, `WriteFile`); the texts that differ are
  in the lesson's `windows: WinLesson`, sections shared by both versions
  are consts. The backend runs the version for its own OS (`run::Os`);
  a lesson page asks it which (`os` in `/api/run/{arch}/tools`), shows
  that version, and has a Linux/Windows switch - Run only for the
  backend's OS. Tests: x86-64 Windows programs run under Wine, Arm
  Windows programs are built only (nothing on x86-64 runs them). A new
  lesson or program gets both versions.
- **Running code is loopback-only and sandboxed** (`backend/src/run.rs`,
  `api::loopback_only`): Host and Origin must be loopback, and every step
  (the assembler too: `.incbin` reads files) runs in bwrap with the home
  folder hidden. Do not loosen either without saying so.
  **Windows has no bwrap** (pde chose, 2026-12-30): every step runs in a
  job object (time, 256 MiB, one process, killed at the end), which does
  not hide files - so on Windows exercises are refused until
  `HW_APP_SANDBOX=0` is set, and the run help says what that means.
  `just check-windows` (part of `gate-rust`) type-checks that code here.
- **`dioxus` stays `=`-pinned to the dx in flake.nix**; bump both together.
  `dioxus-router` stays a caret range.

## Where the rest lives

Topic notes go in `docs/claude/`, one file per area, each self-contained.

| file in `docs/claude/` | read it before |
|---|---|

# hw

Beginner assembly courses for Arm (AArch64) and x86-64 (Intel, AMD), with exercises you edit and run in the page. An [axum](https://github.com/tokio-rs/axum) backend and a
[Dioxus](https://dioxuslabs.com) 0.7 web frontend, laid out like `ldap`.

## Layout

```
backend/          axum API (/api/*) + serves the web bundle
frontend/fro/     Dioxus web UI (wasm), Tailwind + daisyUI
tools/hw-cli/     ask a running backend for /api/health from a terminal
systemd/          user unit for the installed copy
docs/             docs; docs/claude/ holds notes for Claude Code
Justfile          every command
flake.nix         dev shell (Rust, dx, wasm-bindgen, node, just)
```

## Run

```sh
nix develop --command just run            # backend on 127.0.0.1:3400
nix develop --command just dev-frontend   # page on :8299, hot reload
```

Installed copy: `just install-service` and `just install-tools` once, then `just deploy`; the page is
then on <http://127.0.0.1:3400>. Settings: `~/.config/hw/env`
(`hw-backend print-env-template` lists them).

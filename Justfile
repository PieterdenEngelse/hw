# The one definition of every command for this project, as in ldap and
# glpi-inv. If a command is worth running twice, it belongs here.
#
# `just` lives in the dev shell, so from outside:
#   nix develop --command just <recipe>

default: build

# Build the backend. The frontend is wasm and is built by dx, never by a
# host-target cargo build.
build:
    cargo build

build-release:
    cargo build --release

# Dev server with hot reload on :8299. Needs the backend running (`just run`):
# Dioxus.toml forwards /api to 127.0.0.1:3400.
dev-frontend: css-build
    dx serve --package hw-frontend --port 8299

# Regenerate the Tailwind/daisyUI stylesheet. Installs the npm tree if absent.
css-build:
    cd frontend/fro && [ -d node_modules ] || npm install --no-audit --no-fund
    cd frontend/fro && npm run css:build

# Build the wasm bundle. css-build first: class names live in the .rs files,
# so a component edit can make output.css stale without touching any CSS.
build-frontend: css-build
    dx build --package hw-frontend

build-frontend-release: css-build
    dx build --release --package hw-frontend

# Build the backend with the deploy profile.
build-deploy:
    cargo build --profile deploy

# Build the wasm bundle with the deploy profile.
build-frontend-deploy: css-build
    dx build --release --profile deploy --package hw-frontend

# Run the backend on :3400.
run:
    cargo run

# Ask a running backend for /api/health from a terminal - "is it the backend
# or the browser".
probe url="":
    cargo run -p hw-cli -- {{url}}

fmt:
    cargo fmt --all

# Fast checks.
gate: check-fonts
    cargo fmt --all -- --check
    cargo test

# Font floors: nothing under 12px, and no sentence at 12px. A paragraph set to
# text-xs without font-mono is a sentence at the floor - use NOTE_CLASS (14px),
# or LABEL_CLASS for a genuine one-line label.
check-fonts:
    #!/usr/bin/env bash
    set -u
    bad=$(grep -rnE 'text-\[([0-9]|1[01])(\.[0-9]+)?px\]' frontend/fro/src --include='*.rs' || true)
    small=$(grep -rnE '\bp \{ class: "[^"]*\btext-xs\b' frontend/fro/src --include='*.rs' | grep -v 'font-mono' || true)
    if [ -n "$bad$small" ]; then
        [ -n "$bad" ] && printf 'Under 12px:\n%s\n' "$bad"
        [ -n "$small" ] && printf 'Sentence at 12px (use NOTE_CLASS or LABEL_CLASS):\n%s\n' "$small"
        exit 1
    fi
    echo "fonts ok"

# The above plus clippy. The frontend needs its own line: default-members is
# the backend and the frontend is wasm, so a root clippy never compiles it.
gate-rust: gate
    cargo clippy --all-targets -- -D warnings
    cargo clippy -p hw-cli --all-targets -- -D warnings
    cargo clippy -p hw-frontend --target wasm32-unknown-unknown -- -D warnings
    just check-windows

# Type-check the backend for Windows (its job object, the Windows paths in
# run.rs) with the dev shell's Windows-target rustc. Checks only: building a
# Windows .exe needs ldap's release setup.
# cargo check, not clippy: clippy-driver brings its own sysroot, which has
# no Windows std.
check-windows:
    RUSTC="$HW_WIN_RUSTC" RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=target/wincheck cargo check -p hw-backend --all-targets --target x86_64-pc-windows-gnu

# Install binary + bundle to ~/.local/lib/hw and (re)start the user service.
# A copy, not a symlink into target/, so `just clean` cannot reach what runs.
# Binary renamed into place (writing over a running binary is ETXTBSY), then
# restart, then the bundle swapped by rotation - see ldap's deploy.
deploy: build-deploy build-frontend-deploy
    #!/usr/bin/env bash
    set -euo pipefail
    lib=~/.local/lib/hw
    mkdir -p "$lib"
    # The backend reads the web bundle from disk on every request, so a new
    # bundle is served at once, without a restart.
    rm -rf "$lib/web.new" "$lib/web.old"
    cp -r target/dx/hw-frontend/release/web/public "$lib/web.new"
    if [ -d "$lib/web" ]; then mv "$lib/web" "$lib/web.old"; fi
    mv "$lib/web.new" "$lib/web"
    rm -rf "$lib/web.old"
    # Restarted only when the backend binary changed, started when it is not
    # running. Last, so it starts with the new bundle.
    if cmp -s target/deploy/hw-backend "$lib/hw-backend"; then
        if systemctl --user is-active --quiet hw.service; then
            echo "backend unchanged: hw.service keeps running; new web bundle in place"
        else
            systemctl --user start hw.service
            echo "backend unchanged; hw.service was not running: started it"
        fi
    else
        cp target/deploy/hw-backend "$lib/.backend.new"
        mv -f "$lib/.backend.new" "$lib/hw-backend"
        systemctl --user restart hw.service
        echo "backend changed: restarted hw.service"
    fi

# One-time setup of the user service: env file, unit, enabled at login.
# The env file is written only if absent - it may hold settings by now. Then
# `just deploy` puts the binary and bundle where the unit expects them.
install-service:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p ~/.config/hw ~/.config/systemd/user
    if [ ! -e ~/.config/hw/env ]; then
        cargo run -q -p hw-backend -- print-env-template \
            | sed "s|^HW_APP_STATIC_DIR=\$|HW_APP_STATIC_DIR=$HOME/.local/lib/hw/web|" \
            > ~/.config/hw/env
        chmod 600 ~/.config/hw/env
        echo "wrote ~/.config/hw/env"
    else
        echo "kept the existing ~/.config/hw/env"
    fi
    install -m 644 systemd/hw.service ~/.config/systemd/user/hw.service
    systemctl --user daemon-reload
    systemctl --user enable hw.service

# The exercise tools (assembler, linker, qemu, bwrap) for the installed
# copy: a Nix build linked at ~/.local/lib/hw/tools, which run.rs finds
# beside the binary (tools/bin). The link is also a GC root, so
# nix-store --gc keeps them. The dev shell has them already.
install-tools:
    mkdir -p ~/.local/lib/hw
    nix build .#asm-tools -o ~/.local/lib/hw/tools
    ls ~/.local/lib/hw/tools/bin | grep -E '^(as|ld|aarch64-unknown-linux-gnu-(as|ld)|qemu-aarch64|bwrap)$'

clean:
    cargo clean
    rm -rf frontend/fro/dist

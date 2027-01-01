{
  description = "hw - axum backend + Dioxus web UI";

  # Same nixpkgs pin as ldap and glpi-inv, so the store already holds this
  # toolchain.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};

      # dioxus 0.7.9 needs wasm-bindgen-cli to match the wasm-bindgen CRATE
      # exactly; nixpkgs ships 0.2.121 and Cargo.lock has 0.2.130. Same pin
      # and hashes as ldap and glpi-inv - see glpi-inv's
      # docs/claude/toolchain-pins.md.
      wasmBindgenCli = pkgs.buildWasmBindgenCli rec {
        src = pkgs.fetchCrate {
          pname = "wasm-bindgen-cli";
          version = "0.2.130";
          hash = "sha256-9Og1O/6/VC3sc5hBjoIWBErmLW2UHGMsTQO+6+m/dng=";
        };
        cargoDeps = pkgs.rustPlatform.fetchCargoVendor {
          inherit src;
          inherit (src) pname version;
          hash = "sha256-j81sUf1m5yXU4FJfGj7GV+hdqVCV8mRmNb0QIsMCjqw=";
        };
      };

      # What the exercises assemble, link and run with (backend/src/run.rs):
      # GNU binutils for x86-64 and for aarch64, and qemu-user to run
      # AArch64 binaries on this x86-64 box. Unwrapped binutils: the Nix
      # wrapper's ld adds flags meant for C programs. bubblewrap is the
      # sandbox. `just install-tools` links this beside the installed
      # binary (tools/bin), which run.rs searches.
      asmTools = pkgs.buildEnv {
        name = "hw-asm-tools";
        paths = [
          pkgs.binutils-unwrapped
          pkgs.pkgsCross.aarch64-multiplatform.buildPackages.binutils-unwrapped
          pkgs.qemu-user
          pkgs.bubblewrap
        ];
        # Both binutils ship the same man and info pages.
        ignoreCollisions = true;
      };

      # The Windows programs of both courses (run.rs, Os::Windows): MinGW-w64
      # binutils make .exe files for x86-64 and for Windows on Arm, and Wine
      # runs the x86-64 ones here, so backend/tests/courses.rs checks them
      # like the Linux ones (the Arm ones are built only: Wine cannot run
      # them on x86-64). Dev shell only - the installed app runs the
      # programs of the OS it runs on. The aarch64 binutils are not in the
      # binary cache; the first `nix develop` builds them (a few minutes).
      winTools = [
        pkgs.pkgsCross.mingwW64.buildPackages.binutils-unwrapped
        pkgs.pkgsCross.ucrtAarch64.buildPackages.binutils-unwrapped
        pkgs.wine64
      ];

      # 32-bit ARM (ARMv7, the ISA CPUlator simulates - pages/simulators.rs):
      # the cross toolchain Debian calls gcc-arm-linux-gnueabihf, its
      # binutils, and qemu-user for qemu-arm. Dev shell only, for trying
      # programs by hand; the app runs no 32-bit ARM. Binaries are named
      # armv7l-unknown-linux-gnueabihf-{as,ld,gcc}. Both are in the binary
      # cache (the soft-float armv5tel set is not).
      arm32Tools = [
        pkgs.pkgsCross.armv7l-hf-multiplatform.buildPackages.binutils-unwrapped
        pkgs.pkgsCross.armv7l-hf-multiplatform.buildPackages.gcc
        pkgs.qemu-user
      ];

      # A rustc for x86_64-pc-windows-gnu: `just check-windows` type-checks
      # the Windows-only code (the job object in run.rs) on this box.
      winRustc = pkgs.pkgsCross.mingwW64.buildPackages.rustc;

      # Release packages (static musl binary, Windows .exe, installers) are
      # not here yet: ldap's flake.nix has the whole set to copy when hw
      # needs them.
    in
    {
      packages.${system} = {
        asm-tools = asmTools;
      };

      devShells.${system}.default = pkgs.mkShell {
        # No system-wide Rust on this machine: this shell is the only way to
        # build, and it carries the C toolchain too - rustc shells out to `cc`
        # for the final link.
        packages = with pkgs; [
          rustc
          cargo
          rustfmt
          clippy
          rust-analyzer
          gcc
          pkg-config

          # Keep the `dioxus` crate pinned to this CLI's exact version.
          dioxus-cli
          wasmBindgenCli
          # The wasm32 linker; without it: "linker `lld` not found".
          lld
          # Tailwind/daisyUI stylesheet only. output.css is committed.
          nodejs
          # wasm-opt for `dx build --release`.
          binaryen

          just
          curl
          jq
        ] ++ winTools ++ arm32Tools;

        RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        RUST_LOG = "hw_backend=debug,tower_http=warn";
        # `just run` and the course tests find the exercise tools here,
        # before the C toolchain's wrapped as/ld on PATH.
        HW_APP_TOOLS_PATH = "${asmTools}/bin";
        HW_WIN_RUSTC = "${winRustc}/bin/rustc";
      };
    };
}

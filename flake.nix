{
  description = "Docs Dog — Opinionated project documentation tool";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
  };

  outputs = inputs @ { self, nixpkgs, flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      perSystem = { config, pkgs, system, ... }:
        {
          devShells.default = pkgs.mkShell {
            name = "docsdog";

            buildInputs = [
              pkgs.cargo
              pkgs.rustc
              pkgs.rustfmt
              pkgs.clippy
              pkgs.rust-analyzer
              pkgs.just
              # docsdog-desktop (Tauri 2 + React)
              pkgs.nodejs_22
              pkgs.pkg-config
              pkgs.xz
            ] ++ pkgs.lib.optionals pkgs.stdenv.isLinux [
              pkgs.webkitgtk_4_1
              pkgs.gtk3
              pkgs.libsoup_3
              pkgs.librsvg
              pkgs.openssl
              pkgs.glib
              pkgs.cairo
              pkgs.pango
              pkgs.gdk-pixbuf
              pkgs.atk
              pkgs.libayatana-appindicator
              pkgs.xdotool
            ];

            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (pkgs.lib.optionals pkgs.stdenv.isLinux [
              pkgs.xz
              pkgs.webkitgtk_4_1
              pkgs.gtk3
              pkgs.libsoup_3
              pkgs.libayatana-appindicator
            ]);

            shellHook = ''
              echo "🐕   Docs Dog"
              echo "      rustc:    $(rustc --version)"
              echo "      cargo:    $(cargo --version)"
              echo ""
              echo "  docsdog-cli:"
              echo "    cargo build       Build the project"
              echo "    cargo run         Run the CLI"
              echo "    cargo test        Run tests"
              echo "    cargo fmt         Format code"
              echo "    cargo clippy      Lint code"
              echo ""
            '';
          };

          packages.docsdog-cli = pkgs.rustPlatform.buildRustPackage {
            pname = "docsdog-cli";
            version = "0.1.0";
            src = ./.;

            cargoLock.lockFile = ./Cargo.lock;
            cargoBuildFlags = [ "-p" "docsdog-cli" ];
            cargoTestFlags = [ "-p" "docsdog-cli" ];

            meta = {
              description = "DocsDog CLI — scaffolds and generates project documentation templates";
              mainProgram = "docsdog";
            };
          };

          packages.default = config.packages.docsdog-cli;

          apps.docsdog-cli = {
            type = "app";
            program = "${config.packages.docsdog-cli}/bin/docsdog";
          };

          apps.default = config.apps.docsdog-cli;
        };
    };
}

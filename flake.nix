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
          # The interactive dev shell is managed by devenv now (see
          # devenv.nix / devenv.yaml at the repo root, loaded via .envrc).
          # That keeps Rust, Node and every native Tauri runtime lib
          # (webkitgtk, gtk3, mesa, curl, ...) resolved from the exact same
          # pinned nixpkgs revision, avoiding glibc/library mismatches that
          # happen when tools are picked up ad-hoc from different nix
          # profiles. This flake is kept for the docsdog-cli package build.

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

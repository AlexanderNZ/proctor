{
  description = "proctor: programming rules as deterministic checks for code that coding agents and people write";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-26.11";
    crane.url = "github:ipetkov/crane";
    # The RustSec advisory database for the cargo-audit check. Update it with `nix flake update advisory-db`.
    advisory-db = {
      url = "github:rustsec/advisory-db";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      advisory-db,
    }:
    let
      systems = [
        "aarch64-darwin"
        "x86_64-linux"
        "aarch64-linux"
      ];
      forEachSystem = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});

      build =
        pkgs:
        let
          craneLib = crane.mkLib pkgs;
          # Rust sources, Cargo files and the *.toml configuration only, so a docs edit does not rebuild.
          src = craneLib.cleanCargoSource ./.;
          commonArgs = {
            inherit src;
            strictDeps = true;
          };
          # The dependencies build once and are shared by the package and every check.
          cargoArtifacts = craneLib.buildDepsOnly commonArgs;
          proctor = craneLib.buildPackage (
            commonArgs
            // {
              inherit cargoArtifacts;
              # Consumers do not run the test suite; the `nextest` check does.
              doCheck = false;
              meta.mainProgram = "proctor";
            }
          );
        in
        {
          inherit
            craneLib
            src
            commonArgs
            cargoArtifacts
            proctor
            ;
        };
    in
    {
      packages = forEachSystem (pkgs: rec {
        proctor = (build pkgs).proctor;
        default = proctor;
      });

      checks = forEachSystem (
        pkgs:
        let
          b = build pkgs;
          withArtifacts = b.commonArgs // {
            inherit (b) cargoArtifacts;
          };
        in
        {
          inherit (b) proctor;

          clippy = b.craneLib.cargoClippy (
            withArtifacts
            // {
              cargoClippyExtraArgs = "--all-targets -- --deny warnings";
            }
          );

          fmt = b.craneLib.cargoFmt { inherit (b) src; };

          nextest = b.craneLib.cargoNextest withArtifacts;

          doc = b.craneLib.cargoDoc (
            withArtifacts
            // {
              env.RUSTDOCFLAGS = "--deny warnings";
            }
          );

          # Licences, banned crates and crate sources (deny.toml). Advisories come from the audit check.
          deny = b.craneLib.cargoDeny { inherit (b) src; };

          audit = b.craneLib.cargoAudit {
            inherit (b) src;
            inherit advisory-db;
          };
        }
      );

      devShells = forEachSystem (pkgs: {
        default = (build pkgs).craneLib.devShell {
          packages = [
            pkgs.rust-analyzer
            pkgs.cargo-nextest
            pkgs.cargo-mutants
            pkgs.cargo-deny
            pkgs.cargo-audit
          ];
        };
      });

      formatter = forEachSystem (pkgs: pkgs.nixfmt);
    };
}

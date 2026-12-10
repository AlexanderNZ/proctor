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

      # The release record (docs/design/release.md): the archives of the latest release, with their hashes.
      # `scripts/release.py apply` writes it in the release commit. It has no asset until the first release.
      release = builtins.fromJSON (builtins.readFile ./nix/release.json);

      # The release binary for one system, with no compiler and no test. A system with no asset has none.
      binaryPackage =
        pkgs:
        let
          asset = release.assets.${pkgs.stdenv.hostPlatform.system} or null;
        in
        nixpkgs.lib.optionalAttrs (asset != null) {
          proctor-bin = pkgs.stdenvNoCC.mkDerivation {
            pname = "proctor-bin";
            inherit (release) version;
            src = pkgs.fetchurl {
              inherit (asset) url sha256;
            };
            dontConfigure = true;
            dontBuild = true;
            # The archive holds one directory with `proctor`, LICENSE and README.md.
            installPhase = ''
              runHook preInstall
              install -Dm755 proctor "$out/bin/proctor"
              runHook postInstall
            '';
            # The file stays as built, so a macOS signature stays valid. The Linux binaries are static.
            dontFixup = true;
            meta.mainProgram = "proctor";
          };
        };

      # The files that the release checks read.
      releaseSource = nixpkgs.lib.fileset.toSource {
        root = ./.;
        fileset = nixpkgs.lib.fileset.unions [
          ./scripts
          ./nix
          ./CHANGELOG.md
          ./Cargo.toml
          ./Cargo.lock
          ./.github/workflows/release.yml
        ];
      };

      build =
        pkgs:
        let
          craneLib = crane.mkLib pkgs;
          # Rust sources, Cargo files and the *.toml configuration, so a docs edit does not rebuild,
          # plus every file under src/rules/: the binary embeds each rule's YAML and explain.md with
          # include_str!, and the example test reads each rule's examples (docs/design/pattern-rules.md).
          src = nixpkgs.lib.cleanSourceWith {
            src = ./.;
            name = "source";
            filter =
              path: type:
              craneLib.filterCargoSources path type || nixpkgs.lib.hasInfix "/src/rules/" (toString path);
          };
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
      packages = forEachSystem (
        pkgs:
        rec {
          proctor = (build pkgs).proctor;
          default = proctor;
        }
        // binaryPackage pkgs
      );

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

          # `proctor check` lists files with `git ls-files`, and its tests make git repositories.
          nextest = b.craneLib.cargoNextest (withArtifacts // { nativeBuildInputs = [ pkgs.git ]; });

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

          # The release record parses, and each asset belongs to the release that the record names. No download.
          release-record = pkgs.runCommand "release-record" { nativeBuildInputs = [ pkgs.python3 ]; } ''
            python3 ${releaseSource}/scripts/release.py --repo ${releaseSource} check-record
            touch $out
          '';

          # The tests of scripts/release.py, and of the release workflow's order of steps.
          release-script =
            pkgs.runCommand "release-script"
              {
                nativeBuildInputs = [
                  (pkgs.python3.withPackages (ps: [
                    ps.pytest
                    ps.pyyaml
                  ]))
                  pkgs.git
                ];
              }
              ''
                export HOME="$TMPDIR"
                cp -r ${releaseSource} source
                chmod -R u+w source
                cd source
                python -m pytest -p no:cacheprovider scripts/tests
                touch $out
              '';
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
            (pkgs.python3.withPackages (ps: [
              ps.pytest
              ps.pyyaml
            ]))
          ];
        };
      });

      formatter = forEachSystem (pkgs: pkgs.nixfmt);
    };
}

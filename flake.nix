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
          # The rules folder is matched from the flake root, so a file in another folder whose path
          # holds "src/rules/" (for example docs/src/rules/) is not kept.
          rulesPrefix = toString ./src/rules + "/";
          src = nixpkgs.lib.cleanSourceWith {
            src = ./.;
            name = "source";
            filter =
              path: type:
              craneLib.filterCargoSources path type || nixpkgs.lib.hasPrefix rulesPrefix (toString path);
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

          # The SARIF that the built binary writes validates against the official SARIF 2.1.0 schema
          # (docs/design/check-engine.md, "One finding, four readers"). It runs the real binary on
          # R1's bad examples, so no Rust dev-dependency is needed for a JSON Schema validator.
          # A second file holds a finding with a reasoned `allow`, so the schema also checks the
          # shape of a suppressed result.
          sarif-schema =
            let
              schema = pkgs.fetchurl {
                url = "https://raw.githubusercontent.com/oasis-tcs/sarif-spec/a560296ca8c921f3bdb8d4a8db57ab83dae968a7/sarif-2.1/schema/sarif-schema-2.1.0.json";
                sha256 = "0bk8l8945jvdyb73ijnl9czkwfzh7aksl9c96j1p92ckc0nvpd63";
              };
            in
            pkgs.runCommand "proctor-sarif-schema"
              {
                nativeBuildInputs = [
                  pkgs.git
                  pkgs.check-jsonschema
                ];
              }
              ''
                export HOME=$TMPDIR XDG_STATE_HOME=$TMPDIR/state
                repo=$TMPDIR/example-repo
                mkdir -p "$repo/src" "$repo/.proctor"
                cp ${./src/rules/no_swallowed_error/examples/rust/bad.rs} "$repo/src/bad.rs"
                cat > "$repo/src/allowed.rs" <<'EOF'
                fn optional_cache(path: &str) {
                    match std::fs::read_to_string(path) {
                        Ok(text) => show(&text),
                        // proctor: allow no-swallowed-error: a missing cache entry is the normal case
                        Err(_) => {}
                    }
                }
                EOF
                printf '[rules]\nno-swallowed-error = "required"\n' > "$repo/.proctor/config.toml"
                cd "$repo"
                git init -q
                status=0
                ${b.proctor}/bin/proctor check --format sarif > out.sarif || status=$?
                # A required finding exits 1; anything else means the run itself went wrong.
                test "$status" -eq 1
                grep -q '"ruleId"' out.sarif
                grep -q '"inSource"' out.sarif
                check-jsonschema --schemafile ${schema} out.sarif
                touch $out
              '';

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
            # The timing tool of the speed budgets (docs/design/pattern-rules.md, docs/design/layers.md § Speed).
            pkgs.hyperfine
            (pkgs.python3.withPackages (ps: [
              ps.pytest
              ps.pyyaml
            ]))
          ];
          # A tree that is not a git work tree (for example a verifier's red-proof
          # copy, made with `cp -R` and with its `.git` removed) is a path flake:
          # each `nix develop`, `nix build` and `nix flake check` there copies the
          # whole tree into the Nix store, filters or not. A `target/` folder in
          # the tree adds about 1 GB to each copy, and each build changes it, so
          # each later call stores a new copy. So, outside a git work tree:
          # - refuse a tree that holds `target/`: the copy must not carry it;
          # - build into a folder beside the tree, never inside it.
          shellHook = ''
            if ! ${pkgs.git}/bin/git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
              if [ -e target ]; then
                echo "proctor dev shell: $PWD is not a git work tree and holds target/." >&2
                echo "Each nix command here copies the whole tree, target/ too, into the Nix store." >&2
                echo "Remove target/ from this copy (rm -r target), then run the command again." >&2
                exit 1
              fi
              export CARGO_TARGET_DIR="$PWD.cargo-target"
              echo "proctor dev shell: not a git work tree; cargo builds into $CARGO_TARGET_DIR" >&2
            fi
          '';
        };
      });

      formatter = forEachSystem (pkgs: pkgs.nixfmt);
    };
}

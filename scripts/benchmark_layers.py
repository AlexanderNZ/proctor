#!/usr/bin/env python3
"""Write the benchmark repository of docs/design/layers.md, section "Speed".

    benchmark_layers.py DIRECTORY [--layers-pack]

The tree has 2,000 source files: 500 each in Rust, Java, TypeScript and C#. The
files are in eight layers. Each file has ten imports: three lead to other files
of its own layer, four to files of lower layers, and three name a library. The
file `.proctor/config.toml` holds the `core` pack and the `[layers]` table. With
`--layers-pack` it also switches the `layers` pack on, and nothing else changes.
The TypeScript half has a `ts/tsconfig.json` that maps `"@/*"` to `./src/*`, and a
TypeScript file imports the files of lower layers through `@/`, so the speed of the
path aliases of docs/design/ts-aliases.md is part of the measure.

The script writes the same bytes each time it runs, on each machine: it uses no
random number, no clock and no network, and it reads nothing but its arguments.
It uses the standard library only. DIRECTORY must not exist, or must be empty.
The script runs `git init` there, because `proctor check` reads the files that
git would commit.

The tree holds no violation of its map. No import goes up to a higher layer, and
no file of the `domain` layer imports a package that the layer bans, so `proctor
check` has no finding to print and the time it takes is the time of the work.
"""

from __future__ import annotations

import argparse
import hashlib
import subprocess
import sys
from pathlib import Path

# The layers, from the top to the bottom. A layer may import the layers below it.
LAYERS: list[str] = ["web", "api", "application", "domain", "storage", "messaging", "platform", "shared"]

# 500 files for each language: the first four layers hold one file more than the others.
FILES_IN_LAYER: list[int] = [63, 63, 63, 63, 62, 62, 62, 62]

SAME_LAYER_IMPORTS: int = 3
LOWER_LAYER_IMPORTS: int = 4
LIBRARY_IMPORTS: int = 3

# The layer that bans packages, and the packages it bans: one list for all four languages, each
# name written as its language writes it. The files of the layer import no banned package, and
# the files of the other layers do, so each name matches an import somewhere in the tree.
BANNING_LAYER: str = "domain"
BANNED_PACKAGES: list[str] = [
    "Microsoft.EntityFrameworkCore",
    "express",
    "jakarta.persistence",
    "org.springframework",
    "tokio",
]

LAYERS_PACK_LINE: str = 'layers = { level = "required", reviewed = 3 }'

LIBRARIES: dict[str, list[str]] = {
    "rust": [
        "std::collections::HashMap",
        "std::fmt::Display",
        "std::io::Read",
        "serde::Serialize",
        "serde::Deserialize",
        "tokio::sync::Mutex",
        "tracing::info",
        "uuid::Uuid",
        "chrono::Utc",
        "anyhow::Result",
        "regex::Regex",
        "bytes::Bytes",
    ],
    "java": [
        "java.util.List",
        "java.util.Map",
        "java.util.Optional",
        "java.time.Instant",
        "java.io.File",
        "java.nio.file.Path",
        "org.slf4j.Logger",
        "com.fasterxml.jackson.databind.ObjectMapper",
        "jakarta.persistence.Entity",
        "org.springframework.stereotype.Service",
        "org.apache.commons.lang3.StringUtils",
        "com.google.common.collect.ImmutableList",
    ],
    "ts": [
        "react",
        "zod",
        "lodash",
        "axios",
        "express",
        "date-fns",
        "uuid",
        "rxjs",
        "node:fs",
        "node:path",
        "@nestjs/common",
        "pg",
    ],
    "csharp": [
        "System.Linq",
        "System.Text",
        "System.Collections.Generic",
        "System.Threading.Tasks",
        "System.IO",
        "Microsoft.Extensions.Logging",
        "Microsoft.EntityFrameworkCore",
        "Newtonsoft.Json",
        "Serilog",
        "AutoMapper",
        "FluentValidation",
        "MediatR",
    ],
}

# The folder of a language's files, and how a language writes a file in a layer.
ROOTS: dict[str, str] = {
    "rust": "rust/src",
    "java": "java/src/main/java/bench",
    "ts": "ts/src",
    "csharp": "csharp/src",
}
EXTENSIONS: dict[str, str] = {"rust": "rs", "java": "java", "ts": "ts", "csharp": "cs"}

# The `tsconfig.json` of the TypeScript half: `@/` is the `src/` folder beside it.
TSCONFIG_PATH: str = "ts/tsconfig.json"
TSCONFIG_TEXT: str = '{\n  "compilerOptions": {\n    "paths": {\n      "@/*": ["./src/*"]\n    }\n  }\n}\n'

# A file is named by its layer and its number: (layer index, file index).
FileRef = tuple[int, int]


class BenchmarkError(Exception):
    """A condition that stops the script. The message names the input at fault."""


def number(*parts: object, modulus: int) -> int:
    """A number from 0 to `modulus - 1` that depends on `parts` and on nothing else.

    It is a SHA-256 digest, not `hash()`: Python seeds the hash of a string at random for each run.
    """
    digest = hashlib.sha256("/".join(str(part) for part in parts).encode()).digest()
    return int.from_bytes(digest[:8], "big") % modulus


def pascal(name: str) -> str:
    return name[:1].upper() + name[1:]


def stem(language: str, ref: FileRef) -> str:
    """The name of a file without its ending."""
    layer, index = ref
    if language in ("rust", "ts"):
        return f"f{index:04d}"
    return f"{pascal(LAYERS[layer])}F{index:04d}"


def class_name(ref: FileRef) -> str:
    """The name of the one type that a file declares."""
    layer, index = ref
    return f"{pascal(LAYERS[layer])}F{index:04d}"


def file_path(language: str, ref: FileRef) -> str:
    layer, _index = ref
    folder = LAYERS[layer]
    return f"{ROOTS[language]}/{folder}/{stem(language, ref)}.{EXTENSIONS[language]}"


def pick_targets(language: str, source: FileRef) -> list[FileRef]:
    """The files that one file imports: distinct, never the file itself, never in a higher layer."""
    layer, index = source
    chosen: list[FileRef] = []
    slots = [(slot, True) for slot in range(SAME_LAYER_IMPORTS)]
    slots += [(SAME_LAYER_IMPORTS + slot, False) for slot in range(LOWER_LAYER_IMPORTS)]
    for slot, same_layer in slots:
        # The last layer has no layer below it, so its "lower" imports stay in the layer.
        lower_layers = range(layer + 1, len(LAYERS))
        attempt = 0
        while True:
            if same_layer or not lower_layers:
                target_layer = layer
            else:
                target_layer = lower_layers[number(language, source, slot, "layer", attempt, modulus=len(lower_layers))]
            target = (target_layer, number(language, source, slot, "file", attempt, modulus=FILES_IN_LAYER[target_layer]))
            if target != source and target not in chosen:
                chosen.append(target)
                break
            attempt += 1
    return chosen


def is_banned(library: str) -> bool:
    """True when a name of `BANNED_PACKAGES` bans the library: it is that name or is under it."""
    return any(library == name or library.startswith((f"{name}.", f"{name}/", f"{name}::")) for name in BANNED_PACKAGES)


def pick_libraries(language: str, source: FileRef) -> list[str]:
    names = LIBRARIES[language]
    if LAYERS[source[0]] == BANNING_LAYER:
        names = [name for name in names if not is_banned(name)]
    start = number(language, source, "library", modulus=len(names))
    return [names[(start + offset) % len(names)] for offset in range(LIBRARY_IMPORTS)]


def render_rust(source: FileRef, targets: list[FileRef], libraries: list[str]) -> str:
    lines = [f"//! Benchmark file {LAYERS[source[0]]}/{stem('rust', source)}, written by scripts/benchmark_layers.py."]
    for target in targets:
        lines.append(f"use crate::{LAYERS[target[0]]}::{stem('rust', target)}::{class_name(target)};")
    lines += [f"use {library};" for library in libraries]
    lines += ["", f"pub struct {class_name(source)};"]
    return "\n".join(lines) + "\n"


def render_ts(source: FileRef, targets: list[FileRef], libraries: list[str]) -> str:
    lines = [f"// Benchmark file {LAYERS[source[0]]}/{stem('ts', source)}, written by scripts/benchmark_layers.py."]
    for target in targets:
        # A file of the same layer is imported by a relative path, a file of a lower layer through
        # the alias.
        where = "." if target[0] == source[0] else f"@/{LAYERS[target[0]]}"
        lines.append(f'import {{ {class_name(target)} }} from "{where}/{stem("ts", target)}";')
    for number_of, library in enumerate(libraries):
        lines.append(f'import * as lib{number_of} from "{library}";')
    lines += ["", f"export class {class_name(source)} {{}}"]
    return "\n".join(lines) + "\n"


def render_java(source: FileRef, targets: list[FileRef], libraries: list[str]) -> str:
    lines = [f"package bench.{LAYERS[source[0]]};", ""]
    lines += [f"import bench.{LAYERS[target[0]]}.{class_name(target)};" for target in targets]
    lines += [f"import {library};" for library in libraries]
    lines += ["", f"public class {class_name(source)} {{}}"]
    return "\n".join(lines) + "\n"


def render_csharp(source: FileRef, targets: list[FileRef], libraries: list[str]) -> str:
    lines = [f"using static Bench.{pascal(LAYERS[target[0]])}.{class_name(target)};" for target in targets]
    lines += [f"using {library};" for library in libraries]
    lines += ["", f"namespace Bench.{pascal(LAYERS[source[0]])};", "", f"public static class {class_name(source)} {{}}"]
    return "\n".join(lines) + "\n"


RENDERERS = {"rust": render_rust, "ts": render_ts, "java": render_java, "csharp": render_csharp}


def layer_map() -> str:
    """The `[layers]` table. A layer may import each layer below it, so the map has no cycle."""
    blocks: list[str] = []
    for position, layer in enumerate(LAYERS):
        paths = ", ".join(f'"{ROOTS[language]}/{layer}/**"' for language in ROOTS)
        below = ", ".join(f'"{lower}"' for lower in LAYERS[position + 1 :])
        banned = ""
        if layer == BANNING_LAYER:
            names = ", ".join(f'"{name}"' for name in BANNED_PACKAGES)
            banned = f"banned-packages = [{names}]\n"
        blocks.append(f"[layers.{layer}]\npaths = [{paths}]\nmay-import = [{below}]\n{banned}")
    return "\n".join(blocks)


def config(layers_pack: bool) -> str:
    packs = ['core = { level = "required", reviewed = 1 }']
    if layers_pack:
        packs.append(LAYERS_PACK_LINE)
    header = (
        "# The benchmark repository of docs/design/layers.md, section \"Speed\".\n"
        "# Written by scripts/benchmark_layers.py. Do not edit it: write the tree again.\n"
        "\n"
        "[packs]\n" + "\n".join(packs) + "\n\n"
    )
    return header + layer_map()


def tree(layers_pack: bool) -> dict[str, str]:
    """Every file of the benchmark repository: its path from the top, and its text."""
    files: dict[str, str] = {".proctor/config.toml": config(layers_pack), TSCONFIG_PATH: TSCONFIG_TEXT}
    for language in ROOTS:
        for layer, count in enumerate(FILES_IN_LAYER):
            for index in range(count):
                source = (layer, index)
                text = RENDERERS[language](source, pick_targets(language, source), pick_libraries(language, source))
                files[file_path(language, source)] = text
    return files


def write_tree(directory: Path, layers_pack: bool) -> int:
    if directory.exists() and (not directory.is_dir() or any(directory.iterdir())):
        raise BenchmarkError(f"{directory} exists and is not an empty directory")
    files = tree(layers_pack)
    for path, text in files.items():
        target = directory / path
        target.parent.mkdir(parents=True, exist_ok=True)
        # Bytes, not text: a platform must not change the line endings.
        target.write_bytes(text.encode())
    try:
        done = subprocess.run(["git", "init", "--quiet"], cwd=directory, capture_output=True, text=True)
    except FileNotFoundError as error:
        raise BenchmarkError("git is not installed or not on PATH") from error
    if done.returncode != 0:
        raise BenchmarkError(f"git init failed in {directory}: {done.stderr.strip()}")
    # The two files that are not source files: the configuration and the `tsconfig.json`.
    return len(files) - 2


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Write the benchmark repository of the layers design.")
    parser.add_argument("directory", type=Path, help="the folder to write; it must not exist, or must be empty")
    parser.add_argument(
        "--layers-pack",
        action="store_true",
        help="also switch the `layers` pack on in .proctor/config.toml",
    )
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    try:
        count = write_tree(args.directory, args.layers_pack)
    except BenchmarkError as error:
        print(f"benchmark_layers.py: error: {error}", file=sys.stderr)
        return 1
    print(f"wrote {count} source files, .proctor/config.toml and {TSCONFIG_PATH} to {args.directory}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

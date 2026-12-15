"""`scripts/benchmark_layers.py`: the benchmark repository of docs/design/layers.md, section "Speed".

Each case runs the script as a command, as a person does, and reads the tree
that it writes. The expected counts come from the design, not from the script.
"""

import hashlib
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts" / "benchmark_layers.py"

EXTENSIONS = {"rust": ".rs", "java": ".java", "ts": ".ts", "csharp": ".cs"}

# One line that imports something, by language.
IMPORT_LINE = {
    "rust": re.compile(r"^use .+;$"),
    "java": re.compile(r"^import .+;$"),
    "ts": re.compile(r"^import .+;$"),
    "csharp": re.compile(r"^using .+;$"),
}


def write_tree(directory: Path, *flags: str, hash_seed: str = "0") -> subprocess.CompletedProcess:
    """Run the script. A set `PYTHONHASHSEED` shows that no result depends on Python's string hash."""
    environment = {**os.environ, "PYTHONHASHSEED": hash_seed}
    return subprocess.run(
        [sys.executable, str(SCRIPT), str(directory), *flags],
        capture_output=True,
        text=True,
        env=environment,
    )


def read_tree(directory: Path) -> dict[str, bytes]:
    """Every file of the tree, by its path from the top, apart from git's own folder."""
    return {
        path.relative_to(directory).as_posix(): path.read_bytes()
        for path in sorted(directory.rglob("*"))
        if path.is_file() and ".git" not in path.relative_to(directory).parts
    }


@pytest.fixture(scope="module")
def tree(tmp_path_factory) -> tuple[Path, dict[str, bytes]]:
    directory = tmp_path_factory.mktemp("bench") / "repo"
    done = write_tree(directory)
    assert done.returncode == 0, done.stderr
    return directory, read_tree(directory)


def source_files(files: dict[str, bytes], language: str) -> dict[str, str]:
    return {path: text.decode() for path, text in files.items() if path.startswith(f"{language}/") and path.endswith(EXTENSIONS[language])}


def test_two_runs_with_different_hash_seeds_write_the_same_bytes(tmp_path, tree):
    _directory, first = tree
    done = write_tree(tmp_path / "again", hash_seed="12345")
    assert done.returncode == 0, done.stderr
    second = read_tree(tmp_path / "again")
    assert first.keys() == second.keys()
    differing = [path for path in first if first[path] != second[path]]
    assert differing == []


def test_the_tree_is_pinned_by_one_digest_so_a_change_is_a_visible_diff(tree):
    _directory, files = tree
    digest = hashlib.sha256()
    for path in sorted(files):
        digest.update(path.encode() + b"\0" + files[path] + b"\0")
    assert digest.hexdigest() == "adcdfc8105d1895ef7678f12fced75db865128341e8772cbdc8417f3e1863c3c"


def test_the_tree_is_a_git_repository(tree):
    directory, _files = tree
    assert (directory / ".git").is_dir()


@pytest.mark.parametrize("language", sorted(EXTENSIONS))
def test_500_source_files_in_each_language(tree, language):
    _directory, files = tree
    assert len(source_files(files, language)) == 500


def test_2000_source_files_and_one_configuration_file(tree):
    _directory, files = tree
    assert len(files) == 2001
    assert ".proctor/config.toml" in files


@pytest.mark.parametrize("language", sorted(EXTENSIONS))
def test_each_file_has_ten_imports(tree, language):
    _directory, files = tree
    wrong = {
        path: count
        for path, text in source_files(files, language).items()
        if (count := sum(1 for line in text.splitlines() if IMPORT_LINE[language].match(line))) != 10
    }
    assert wrong == {}


def test_the_map_has_eight_layers_and_each_holds_files_of_every_language(tree):
    _directory, files = tree
    layers = tomllib.loads(files[".proctor/config.toml"].decode())["layers"]
    assert len(layers) == 8
    all_files = [path for path in files if path != ".proctor/config.toml"]
    for name, layer in layers.items():
        prefixes = [glob.removesuffix("**") for glob in layer["paths"]]
        assert len(prefixes) == 4, name
        for prefix in prefixes:
            assert any(path.startswith(prefix) for path in all_files), (name, prefix)


def layer_of(path: str, layers: dict) -> str | None:
    for name, layer in layers.items():
        if any(path.startswith(glob.removesuffix("**")) for glob in layer["paths"]):
            return name
    return None


def relative_imports(text: str) -> list[str]:
    return re.findall(r'^import \{ \w+ \} from "(\.[^"]*)";$', text, flags=re.MULTILINE)


def crate_imports(text: str) -> list[str]:
    return re.findall(r"^use (crate::[\w:]+)::\w+;$", text, flags=re.MULTILINE)


def targets(path: str, text: str) -> list[str]:
    """The files that the Rust or TypeScript imports of one file lead to, written out by hand from the design."""
    if path.startswith("rust/"):
        return [f"rust/src/{'/'.join(use.split('::')[1:])}.rs" for use in crate_imports(text)]
    folder = Path(path).parent
    return [os.path.normpath(folder / f"{name}.ts").replace(os.sep, "/") for name in relative_imports(text)]


@pytest.mark.parametrize("language", ["rust", "ts"])
def test_imports_lead_to_files_inside_the_layer_and_in_other_layers_and_to_libraries(tree, language):
    _directory, files = tree
    layers = tomllib.loads(files[".proctor/config.toml"].decode())["layers"]
    inside = across = libraries = 0
    for path, text in source_files(files, language).items():
        led_to = targets(path, text)
        for target in led_to:
            assert target in files, f"{path} imports {target}, which is not in the tree"
            source_layer, target_layer = layer_of(path, layers), layer_of(target, layers)
            if source_layer == target_layer:
                inside += 1
            else:
                across += 1
                assert target_layer in layers[source_layer]["may-import"], f"{path} imports upward into {target_layer}"
        libraries += 10 - len(led_to)
    # 500 files, each with three imports of its own layer, four of lower layers and three of libraries.
    # The last layer has no lower layer, so its four "lower" imports stay inside it.
    assert across == 4 * (500 - 62)
    assert inside == 3 * 500 + 4 * 62
    assert libraries == 3 * 500


def test_the_layers_pack_flag_changes_the_configuration_and_nothing_else(tmp_path, tree):
    _directory, plain = tree
    done = write_tree(tmp_path / "with-pack", "--layers-pack")
    assert done.returncode == 0, done.stderr
    with_pack = read_tree(tmp_path / "with-pack")
    differing = [path for path in plain if plain[path] != with_pack[path]]
    assert differing == [".proctor/config.toml"]
    packs = tomllib.loads(with_pack[".proctor/config.toml"].decode())["packs"]
    assert packs == {
        "core": {"level": "required", "reviewed": 1},
        "layers": {"level": "required", "reviewed": 3},
    }
    assert "layers" not in tomllib.loads(plain[".proctor/config.toml"].decode())["packs"]
    assert tomllib.loads(plain[".proctor/config.toml"].decode())["layers"] == tomllib.loads(with_pack[".proctor/config.toml"].decode())["layers"]


def test_a_directory_with_files_is_refused_and_left_as_it_was(tmp_path):
    (tmp_path / "keep.txt").write_text("mine")
    done = write_tree(tmp_path)
    assert done.returncode == 1
    assert "not an empty directory" in done.stderr
    assert [path.name for path in tmp_path.iterdir()] == ["keep.txt"]

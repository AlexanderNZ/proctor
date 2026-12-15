//! The paths that a gate guards or reads: include and except globs, and single
//! files, relative to the git top level (docs/design/read-first-gate.md, "The
//! configuration").

use std::path::{Component, Path, PathBuf};

use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};
use serde::Deserialize;

/// The files of a repository that a `source-edit` gate guards: a path that
/// matches a `paths` glob and no `except` glob. A `*` matches within one
/// folder name, and `**` matches across folders.
///
/// A value of this type holds valid globs only: deserializing one checks them.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "RawPathSet")]
pub struct PathSet {
    include: GlobSet,
    exclude: GlobSet,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct RawPathSet {
    paths: Vec<String>,
    #[serde(default)]
    except: Vec<String>,
}

impl TryFrom<RawPathSet> for PathSet {
    type Error = String;

    fn try_from(raw: RawPathSet) -> Result<Self, Self::Error> {
        if raw.paths.is_empty() {
            return Err("`source-edit.paths` must hold at least one glob".to_owned());
        }
        let include = compile_globs("source-edit.paths", &raw.paths)?;
        let exclude = compile_globs("source-edit.except", &raw.except)?;
        Ok(Self { include, exclude })
    }
}

/// The glob set of `patterns`, or the message that names `field` and says what is wrong with
/// a glob: empty, a drive prefix, absolute, with `..`, or not valid. This is the one rule of
/// a glob that a configuration holds.
///
/// # Errors
///
/// A message that names `field`, when a glob is empty, looks like a drive prefix, is absolute,
/// holds `..`, or is not a valid glob.
pub fn compile_globs(field: &str, patterns: &[String]) -> Result<GlobSet, String> {
    let mut set = GlobSetBuilder::new();
    for written in patterns {
        // A leading `./` names the same place as no `./`: strip it once, here,
        // so each later step sees the plain glob.
        let pattern = written.strip_prefix("./").unwrap_or(written);
        if pattern.is_empty() {
            return Err(format!("`{field}` holds an empty glob"));
        }
        if looks_like_a_drive(pattern) {
            return Err(format!(
                "`{field}` holds the glob {written:?}: it looks like a Windows drive prefix (a `:` as its second character), and a glob is relative to the repository"
            ));
        }
        if leaves_the_repository(pattern) {
            return Err(format!(
                "`{field}` holds the glob {written:?}: a glob is relative to the repository, with no leading `/` and no `..`"
            ));
        }
        let glob: Glob = GlobBuilder::new(pattern)
            .literal_separator(true)
            .build()
            .map_err(|error| format!("`{field}` holds the glob {written:?}: {error}"))?;
        let _ = set.add(glob);
    }
    set.build()
        .map_err(|error| format!("`{field}` cannot be used: {error}"))
}

/// True when the second character is a colon, as in the drive prefix `C:`.
/// This holds on every OS, so one configuration means the same everywhere.
fn looks_like_a_drive(pattern: &str) -> bool {
    pattern.chars().nth(1) == Some(':')
}

/// True for a glob that is absolute (a leading separator) or holds a `..`
/// folder name. A `\` counts as a separator, so the rule holds on every OS.
fn leaves_the_repository(pattern: &str) -> bool {
    let separators = ['/', '\\'];
    pattern.starts_with(separators) || pattern.split(separators).any(|name| name == "..")
}

impl PathSet {
    /// True when `file` is inside the repository at `top_level` and its path
    /// there matches a `paths` glob and no `except` glob. A relative `file` is
    /// relative to `cwd`. Both `.` and `..` components are resolved by name:
    /// no file system is read.
    #[must_use]
    pub fn covers(&self, file: &Path, cwd: &Path, top_level: &Path) -> bool {
        let Some(relative) = relative_to(file, cwd, top_level) else {
            return false;
        };
        self.include.is_match(&relative) && !self.exclude.is_match(&relative)
    }
}

/// The `check.exclude` globs: files of a repository that `check` skips, each relative to the top level,
/// with `/` between folder names. A `*` matches within one folder name, and
/// `**` matches across folders. A value of this type holds valid globs only:
/// [`TryFrom`] checks them.
#[derive(Debug, Clone)]
pub struct ExcludedPaths(GlobSet);

impl TryFrom<Vec<String>> for ExcludedPaths {
    type Error = String;

    fn try_from(patterns: Vec<String>) -> Result<Self, Self::Error> {
        compile_globs("check.exclude", &patterns).map(Self)
    }
}

impl ExcludedPaths {
    /// No glob: nothing matches.
    #[must_use]
    pub fn none() -> Self {
        Self(GlobSet::empty())
    }

    /// True when `path`, from the top of the repository, matches a glob.
    #[must_use]
    pub fn matches(&self, path: &str) -> bool {
        self.0.is_match(path)
    }
}

/// A file of a repository, named by a path relative to the git top level. A
/// value of this type has no leading `/`, no drive prefix, no `..` and no `.`
/// folder name, and is not empty: deserializing one checks this.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct RepoPath(PathBuf);

impl TryFrom<String> for RepoPath {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        if looks_like_a_drive(&text) {
            return Err(format!(
                "the file path {text:?} looks like a Windows drive prefix (a `:` as its second character), and a file path is relative to the repository"
            ));
        }
        if leaves_the_repository(&text) {
            return Err(format!(
                "the file path {text:?} must be relative to the repository, with no leading `/` and no `..`"
            ));
        }
        let path = normalised(Path::new(&text));
        if path.as_os_str().is_empty() {
            return Err(format!(
                "the file path {text:?} names no file (it is empty, or only dots)"
            ));
        }
        Ok(Self(path))
    }
}

impl RepoPath {
    /// The path of `file` in the repository at `top_level`, when it is inside
    /// it. A relative `file` is relative to `cwd`. No file system is read.
    #[must_use]
    pub fn within(file: &Path, cwd: &Path, top_level: &Path) -> Option<Self> {
        relative_to(file, cwd, top_level)
            .filter(|relative| !relative.as_os_str().is_empty())
            .map(Self)
    }

    /// The path with `/` between the folder names on every OS: the text that a
    /// refusal shows and a marker name is made from.
    #[must_use]
    pub fn as_text(&self) -> String {
        self.0
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/")
    }
}

/// The path of `file` below `top_level`, or `None` when it is outside.
fn relative_to(file: &Path, cwd: &Path, top_level: &Path) -> Option<PathBuf> {
    let absolute = if file.is_absolute() {
        file.to_path_buf()
    } else {
        cwd.join(file)
    };
    normalised(&absolute)
        .strip_prefix(normalised(top_level))
        .ok()
        .map(Path::to_path_buf)
}

/// The path with each `.` removed and each `..` applied to the component
/// before it.
fn normalised(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                let _ = result.pop();
            }
            other => result.extend([other]),
        }
    }
    result
}

//! The paths that a gate guards: include and except globs, relative to the git
//! top level (docs/design/read-first-gate.md, "The configuration").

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
    paths: Vec<String>,
    except: Vec<String>,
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
        let include = compile("source-edit.paths", &raw.paths)?;
        let exclude = compile("source-edit.except", &raw.except)?;
        Ok(Self {
            paths: raw.paths,
            except: raw.except,
            include,
            exclude,
        })
    }
}

/// Two sets are equal when they hold the same globs in the same order.
impl PartialEq for PathSet {
    fn eq(&self, other: &Self) -> bool {
        self.paths == other.paths && self.except == other.except
    }
}

impl Eq for PathSet {}

fn compile(field: &str, patterns: &[String]) -> Result<GlobSet, String> {
    let mut set = GlobSetBuilder::new();
    for pattern in patterns {
        if pattern.is_empty() {
            return Err(format!("`{field}` holds an empty glob"));
        }
        if leaves_the_repository(pattern) {
            return Err(format!(
                "`{field}` holds the glob {pattern:?}: a glob is relative to the repository, with no leading `/` and no `..`"
            ));
        }
        let glob: Glob = GlobBuilder::new(pattern)
            .literal_separator(true)
            .build()
            .map_err(|error| format!("`{field}` holds the glob {pattern:?}: {error}"))?;
        let _ = set.add(glob);
    }
    set.build()
        .map_err(|error| format!("`{field}` cannot be used: {error}"))
}

/// True for a glob that is absolute (a leading separator or a drive prefix) or
/// holds a `..` folder name.
fn leaves_the_repository(pattern: &str) -> bool {
    let separators = ['/', '\\'];
    let mut chars = pattern.chars();
    let drive = matches!(
        (chars.next(), chars.next()),
        (Some(letter), Some(':')) if letter.is_ascii_alphabetic()
    );
    pattern.starts_with(separators)
        || drive
        || Path::new(pattern).is_absolute()
        || pattern.split(separators).any(|name| name == "..")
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

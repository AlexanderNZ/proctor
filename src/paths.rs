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
        let pattern = plain_glob(written);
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

/// The glob as written, less a leading `./`: a leading `./` names the same place as no `./`, so
/// each later step sees the plain glob.
fn plain_glob(written: &str) -> &str {
    written.strip_prefix("./").unwrap_or(written)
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
    /// True when `path`, from the top of the repository, matches a glob.
    #[must_use]
    pub fn matches(&self, path: &str) -> bool {
        self.0.is_match(path)
    }
}

/// The key of `[check]` whose globs add to the default test paths.
pub const TEST_PATHS_KEY: &str = "test-paths";

/// The key of `[check]` whose globs take globs of the default list away.
pub const DROP_TEST_PATHS_KEY: &str = "drop-test-paths";

/// proctor's default test paths: folder names and file names that only test code uses, so that
/// no production name meets them (docs/design/values-and-secrets.md, "Test code"). The list may
/// only grow: a glob that leaves it would send findings with no trial. A test of the registry
/// compiles it, so a bad glob here is a defect in proctor.
pub const DEFAULT_TEST_PATHS: &[&str] = &[
    // Test folders, in any language.
    "**/test/**",
    "**/tests/**",
    "**/Test/**",
    "**/Tests/**",
    "**/__tests__/**",
    "**/__mocks__/**",
    "**/mocks/**",
    "**/e2e/**",
    "**/fixtures/**",
    "**/__fixtures__/**",
    "**/testdata/**",
    "**/test-utils/**",
    // Test files by name.
    "**/*.test.*",
    "**/*.spec.*",
    "**/*.mock.*",
    "**/*.fixture.*",
    // Java build layouts.
    "**/testFixtures/**",
    "**/integrationTest/**",
    "**/src/it/**",
    // C# test projects, whose names hold a `.`.
    "**/*.*Tests/**",
    "**/*.*Test/**",
    // Rust test files.
    "**/tests.rs",
    "**/test.rs",
    "**/*_test.rs",
    "**/*_tests.rs",
    // Storybook stories.
    "**/*.stories.*",
];

/// Where the test code of a repository is: the default list ([`DEFAULT_TEST_PATHS`]), with the
/// globs of `check.test-paths` added and the globs of `check.drop-test-paths` taken away. A rule
/// that skips test code does not run on a file that matches. The globs mean what the globs of
/// `check.exclude` mean ([`compile_globs`]). A value of this type holds valid globs only:
/// [`TestPaths::new`] checks them.
#[derive(Debug, Clone)]
pub struct TestPaths {
    /// The globs of the default list that the repository keeps.
    kept: GlobSet,
    /// The globs of `check.test-paths`.
    added: GlobSet,
}

impl TestPaths {
    /// The default list, with the globs `added` and less the globs `dropped`. Each glob of
    /// `dropped` must be a glob of the default list, as written there: a glob that is not
    /// cannot take anything away, so it is a typo. A leading `./` is ignored, as in each glob.
    ///
    /// # Errors
    ///
    /// A message that names the key at fault: a glob of `added` or `dropped` that
    /// [`compile_globs`] refuses, or a glob of `dropped` that is not in the default list. A
    /// default glob that does not compile gives a message that names proctor as the cause.
    pub fn new(added: &[String], dropped: &[String]) -> Result<Self, String> {
        let field = |key: &str| format!("check.{key}");
        let added = compile_globs(&field(TEST_PATHS_KEY), added)?;
        let _ = compile_globs(&field(DROP_TEST_PATHS_KEY), dropped)?;
        if let Some(unknown) = dropped
            .iter()
            .find(|written| !DEFAULT_TEST_PATHS.contains(&plain_glob(written)))
        {
            return Err(format!(
                "`{}` holds the glob {unknown:?}, which is not in the default test paths; they are: {}",
                field(DROP_TEST_PATHS_KEY),
                DEFAULT_TEST_PATHS.join(", ")
            ));
        }
        let kept: Vec<String> = DEFAULT_TEST_PATHS
            .iter()
            .filter(|glob| !dropped.iter().any(|written| plain_glob(written) == **glob))
            .map(|glob| (*glob).to_owned())
            .collect();
        let kept = compile_globs("the default test paths", &kept)
            .map_err(|error| format!("this is a bug in proctor: {error}"))?;
        Ok(Self { kept, added })
    }

    /// True when `path`, from the top of the repository, is under a test path.
    #[must_use]
    pub fn matches(&self, path: &str) -> bool {
        self.kept.is_match(path) || self.added.is_match(path)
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

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: which paths are test paths. No rule skips test code yet,
    //! so the binary cannot show it (docs/design/values-and-secrets.md, § The work, ticket 1).

    use super::*;

    fn globs(written: &[&str]) -> Vec<String> {
        written.iter().map(|glob| (*glob).to_owned()).collect()
    }

    fn defaults() -> TestPaths {
        TestPaths::new(&[], &[]).expect("the default list compiles")
    }

    #[test]
    fn a_path_of_each_kind_of_the_default_list_is_a_test_path() {
        let paths = defaults();

        for path in [
            "src/test/java/com/example/billing/PaymentClientTest.java",
            "src/testFixtures/java/com/example/Keys.java",
            "src/integrationTest/java/com/example/Keys.java",
            "app/src/it/java/com/example/Keys.java",
            "web/x.test.ts",
            "web/x.spec.ts",
            "web/x.mock.ts",
            "web/x.fixture.json",
            "web/x.stories.tsx",
            "mocks/handlers.ts",
            "web/__mocks__/api.ts",
            "web/__tests__/api.ts",
            "web/__fixtures__/api.ts",
            "e2e/login.ts",
            "fixtures/keys.ts",
            "pkg/testdata/keys.rs",
            "web/test-utils/keys.ts",
            "Shop.UnitTests/KeysTest.cs",
            "Shop.Tests/Keys.cs",
            "Shop.IntegrationTest/Keys.cs",
            "Tests/Keys.cs",
            "src/Test/Keys.cs",
            "tests/keys.rs",
            "src/tests.rs",
            "src/test.rs",
            "src/keys_test.rs",
            "src/keys_tests.rs",
        ] {
            assert!(paths.matches(path), "{path} is a test path");
        }
    }

    #[test]
    fn a_production_name_that_holds_test_is_not_a_test_path() {
        let paths = defaults();

        for path in [
            "src/main/java/com/example/billing/Credit.java",
            "src/main/java/com/example/Contest.java",
            "src/main/java/com/example/Latest.java",
            "src/latest/keys.ts",
            "Contests/Keys.cs",
            "Shop/Contests/Keys.cs",
            "src/attest.rs",
            "src/testing.rs",
            "src/contest_tests/keys.rs",
            "src/main/java/com/example/AuditIT.java",
        ] {
            assert!(!paths.matches(path), "{path} is not a test path");
        }
    }

    #[test]
    fn a_glob_of_test_paths_adds_to_the_default_list_and_the_default_stays() {
        let paths = TestPaths::new(&globs(&["spec/**"]), &[]).expect("the globs compile");

        assert!(paths.matches("spec/keys.ts"));
        assert!(paths.matches("src/test/keys.ts"));
        assert!(!paths.matches("src/main/keys.ts"));
        assert!(!defaults().matches("spec/keys.ts"));
    }

    #[test]
    fn a_glob_of_drop_test_paths_takes_only_that_glob_of_the_default_list_away() {
        for written in ["**/fixtures/**", "./**/fixtures/**"] {
            let paths = TestPaths::new(&[], &globs(&[written])).expect("the glob is a default");

            assert!(!paths.matches("fixtures/keys.ts"), "{written}");
            assert!(!paths.matches("src/fixtures/keys.ts"), "{written}");
            assert!(paths.matches("src/test/keys.ts"), "{written}");
            assert!(paths.matches("src/__fixtures__/keys.ts"), "{written}");
        }
    }

    #[test]
    fn a_glob_both_added_and_dropped_is_a_test_path() {
        let both = globs(&["**/e2e/**"]);

        let paths = TestPaths::new(&both, &both).expect("the glob is a default");

        assert!(paths.matches("e2e/login.ts"));
    }

    #[test]
    fn a_dropped_glob_that_is_not_in_the_default_list_is_an_error_that_names_it() {
        assert_eq!(
            TestPaths::new(&[], &globs(&["**/fixture/**"]))
                .map(|_| ())
                .map_err(|error| error.split("; they are").next().map(str::to_owned)),
            Err(Some(
                "`check.drop-test-paths` holds the glob \"**/fixture/**\", which is not in the default test paths"
                    .to_owned()
            ))
        );
    }

    #[test]
    fn a_glob_of_a_letter_case_that_the_default_list_does_not_have_cannot_be_dropped() {
        assert!(TestPaths::new(&[], &globs(&["**/FIXTURES/**"])).is_err());
    }

    #[test]
    fn letter_case_counts_as_written() {
        let paths = defaults();

        assert!(paths.matches("src/Tests/Keys.cs"));
        assert!(!paths.matches("src/TESTS/Keys.cs"));
    }
}

//! `proctor check`: find the files git would commit, run the rules that the
//! repository turned on, and report (docs/design/check-engine.md).
//!
//! Three places touch the outside world. [`committable_files`] runs a process
//! (`git ls-files`). [`sources`] reads source files. `write_log` reads the clock and
//! appends to the findings log. [`find`] takes plain values.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Instant, SystemTime};

use crate::allow;
use crate::boundary::{self, Stop, Tsconfig};
use crate::config::{self, EnabledRule, Environment};
use crate::finding::{Finding, Fingerprint, Level};
use crate::language::Language;
use crate::layers::LayerMap;
use crate::log;
use crate::output::{self, Format};
use crate::paths::ExcludedPaths;
use crate::pattern::{LanguagePattern, Pattern, PatternError};
use crate::rules::RuleKind;
use crate::words::{FilledWords, GapError};

/// What `proctor check` ends with: the text for each stream and the exit code.
#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    /// The findings, and nothing else, so a tool can pipe them.
    pub stdout: String,
    /// Everything else: the summary, the opt-in notice and errors.
    pub stderr: String,
    /// 0: no required finding. 1: at least one. 2: proctor could not do its job.
    pub exit_code: u8,
}

impl Report {
    /// A report that has an error on stderr, and exit code 2.
    pub(crate) fn failed(message: &dyn fmt::Display) -> Self {
        Self {
            stdout: String::new(),
            stderr: format!("proctor: error: {message}\n"),
            exit_code: 2,
        }
    }
}

/// What the command line asks of `check`.
#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// A flagged finding fails the check, like a required one.
    pub strict: bool,
    /// Print the report-only findings too. It changes no exit code.
    pub include_report_only: bool,
    pub format: Format,
}

/// A source file that a rule can check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// From the top of the repository, with `/` between folders.
    pub path: String,
    pub language: Language,
    pub text: String,
}

impl Source {
    /// The text of line `number`, counted from 1, without its line break. It is
    /// empty for a number past the last line.
    #[must_use]
    pub fn line(&self, number: usize) -> &str {
        self.text
            .lines()
            .nth(number.saturating_sub(1))
            .unwrap_or_default()
    }
}

/// Something that stops the check from running: git, the disk or a pattern.
#[derive(Debug, PartialEq, Eq)]
pub struct CheckError(String);

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CheckError {}

impl From<GapError> for CheckError {
    fn from(error: GapError) -> Self {
        // The words of a rule and the values of its findings come from proctor, so the
        // defect is in proctor.
        Self(format!("this is a bug in proctor: {error}"))
    }
}

impl From<PatternError> for CheckError {
    fn from(error: PatternError) -> Self {
        // A pattern that does not parse is a defect in proctor, so the message says so.
        Self(format!("this is a bug in proctor: {error}"))
    }
}

/// Run the check for the repository that holds `cwd`. Report-only findings go
/// to the findings log under the state folder of `environment`.
#[must_use]
pub fn run(cwd: &Path, options: Options, environment: &Environment) -> Report {
    let started = Instant::now();
    let Some(top_level) = config::top_level(cwd) else {
        return Report::failed(&config::NOT_A_REPOSITORY);
    };
    if !top_level.join(".proctor").is_dir() {
        return Report {
            stdout: String::new(),
            stderr: "proctor: this repository has not opted in: it has no .proctor/ folder, so nothing was checked\n"
                .to_owned(),
            exit_code: 0,
        };
    }
    let settings = match config::check_config(&config::repository_file(&top_level)) {
        Ok(settings) => settings,
        Err(error) => return Report::failed(&error),
    };
    let files = match committable_files(&top_level) {
        Ok(files) => files,
        Err(error) => return Report::failed(&error),
    };
    if let Some(layers) = &settings.layers
        && let Err(message) = layers.check_files(&files)
    {
        return Report::failed(&config::config_error(
            &config::repository_file(&top_level),
            &message,
        ));
    }
    let sources = match sources(&top_level, &files, &settings.exclude) {
        Ok(sources) => sources,
        Err(error) => return Report::failed(&error),
    };
    let aliased = match aliased_tsconfigs(&top_level, &settings, &sources, &files) {
        Ok(aliased) => aliased,
        Err(error) => return Report::failed(&error),
    };
    let found = match find(
        &settings.rules,
        &sources,
        settings.layers.as_ref(),
        &files,
        &aliased,
    ) {
        Ok(found) => found,
        Err(FindError::Broken(error)) => return Report::failed(&error),
        Err(FindError::Blind(message)) => {
            return Report::failed(&config::config_error(
                &config::repository_file(&top_level),
                &message,
            ));
        }
    };
    let findings = found.findings;
    let notes: Vec<String> = settings.notes.iter().chain(&found.lines).cloned().collect();
    // A report-only finding cannot fail a build, so a lost log is a warning, not an error.
    let warning = match write_log(&findings, &top_level, environment) {
        Ok(()) => String::new(),
        Err(error) => {
            format!("proctor: warning: {error}; the report-only findings were not logged\n")
        }
    };
    let blocking = findings
        .iter()
        .any(|finding| !finding.is_allowed() && finding.level.fails_the_check(options.strict));
    let printed: Vec<Finding<'_>> = findings
        .iter()
        .filter(|finding| options.include_report_only || finding.level != Level::ReportOnly)
        .cloned()
        .collect();
    Report {
        stdout: output::render(options.format, &printed),
        stderr: notes_text(options.format, &notes)
            + &warning
            + &output::summary(&findings, sources.len(), started.elapsed()),
        exit_code: u8::from(blocking),
    }
}

/// The notes as text for stderr, one line each: the pack notes, then the lines about what the
/// boundary rules could not see. The `agent` format gets none: a rule on trial is silent to an
/// agent, choosing a level is a person's call (docs/design/packs.md, "A rule that arrives
/// later"), and what proctor cannot see is for the person who reads the new rules' findings
/// (docs/design/layers.md, "What proctor can't see").
fn notes_text(format: Format, notes: &[String]) -> String {
    if format == Format::Agent {
        return String::new();
    }
    notes
        .iter()
        .flat_map(|note| [note.as_str(), "\n"])
        .collect()
}

/// The `tsconfig*.json` files with a `"paths"` key that cover a TypeScript file in a layer
/// (docs/design/layers.md, "A rule that would see nothing"). Nothing is read when no boundary
/// rule runs, or when the repository has no layer map. `check.exclude` does not apply to a
/// `tsconfig`.
///
/// # Errors
///
/// A [`CheckError`] when a `tsconfig` that may matter cannot be read.
fn aliased_tsconfigs(
    top_level: &Path,
    settings: &config::CheckConfig,
    sources: &[Source],
    files: &[String],
) -> Result<Vec<Tsconfig>, CheckError> {
    let Some(map) = &settings.layers else {
        return Ok(Vec::new());
    };
    if !boundary::follows_imports(&settings.rules) {
        return Ok(Vec::new());
    }
    let mut aliased = Vec::new();
    for tsconfig in boundary::tsconfigs_over_layers(map, sources, files) {
        let bytes = match fs::read(top_level.join(&tsconfig.path)) {
            Ok(bytes) => bytes,
            // Only rules on trial run, and they never stop the run. A file that proctor cannot
            // read may hold the key, so the rules count it as aliased and do not run.
            Err(_) if !boundary::asked_to_follow_imports(&settings.rules) => {
                aliased.push(tsconfig);
                continue;
            }
            Err(error) => {
                return Err(CheckError(format!(
                    "{}: cannot read the file: {error}",
                    tsconfig.path
                )));
            }
        };
        let key = boundary::ALIAS_KEY_TEXT.as_bytes();
        if bytes.windows(key.len()).any(|window| window == key) {
            aliased.push(tsconfig);
        }
    }
    Ok(aliased)
}

/// Append the report-only findings to the findings log. Nothing is written,
/// and no state folder is needed, when there are none.
fn write_log(
    findings: &[Finding<'_>],
    top_level: &Path,
    environment: &Environment,
) -> Result<(), log::LogError> {
    let report_only: Vec<Finding<'_>> = findings
        .iter()
        .filter(|finding| finding.level == Level::ReportOnly)
        .cloned()
        .collect();
    if report_only.is_empty() {
        return Ok(());
    }
    log::append(
        environment.state_dir().as_deref(),
        top_level,
        &output::jsonl(&report_only),
        SystemTime::now(),
    )
}

/// Every file that git would commit: tracked files, and new files that `.gitignore` does
/// not exclude. A tracked file that is gone from the working tree, a submodule folder and a
/// broken link are not files that git would commit, so they are left out. Each path is from
/// the top of the repository, with `/` between folders. The result is sorted by path.
///
/// # Errors
///
/// A [`CheckError`] when git cannot list the files, or lists a path that is not UTF-8.
pub fn committable_files(top_level: &Path) -> Result<Vec<String>, CheckError> {
    let listing = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .current_dir(top_level)
        .output()
        .map_err(|error| CheckError(format!("cannot run git: {error}")))?;
    if !listing.status.success() {
        return Err(CheckError(format!(
            "git ls-files failed: {}",
            String::from_utf8_lossy(&listing.stderr).trim()
        )));
    }
    let paths: BTreeSet<&[u8]> = listing
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .collect();

    let mut files = Vec::new();
    for path in paths {
        let path = std::str::from_utf8(path).map_err(|_| {
            CheckError(format!(
                "git lists a path that is not UTF-8: {}",
                String::from_utf8_lossy(path)
            ))
        })?;
        if top_level.join(path).is_file() {
            files.push(path.to_owned());
        }
    }
    Ok(files)
}

/// The files of `files` (from [`committable_files`]) that a rule can check: a file in a
/// language that proctor parses, less the files that match `exclude`. The result keeps the
/// order of `files`.
///
/// # Errors
///
/// A [`CheckError`] when a source file cannot be read as UTF-8 text.
pub fn sources(
    top_level: &Path,
    files: &[String],
    exclude: &ExcludedPaths,
) -> Result<Vec<Source>, CheckError> {
    let mut sources = Vec::new();
    for path in files {
        let Some(language) = Language::of_path(path) else {
            continue;
        };
        if exclude.matches(path) {
            continue;
        }
        let bytes = fs::read(top_level.join(path))
            .map_err(|error| CheckError(format!("{path}: cannot read the file: {error}")))?;
        let text = String::from_utf8(bytes)
            .map_err(|_| CheckError(format!("{path}: the file is not valid UTF-8")))?;
        sources.push(Source {
            path: path.clone(),
            language,
            text,
        });
    }
    Ok(sources)
}

/// The findings of the enabled rules in the sources, with the `allow` comments
/// applied (`allow::apply`), sorted by file, line and rule (then by column).
/// Each pattern is parsed once. The boundary rules judge the imports of the sources
/// against `layers`, the layer map, with `files` (from [`committable_files`]) as the files
/// that an import can name, and `aliased` as the `tsconfig` files with a `"paths"` key
/// (`boundary::find`).
///
/// # Errors
///
/// [`FindError::Broken`] when a rule's pattern does not parse, or when the words of a rule
/// name a gap that its findings do not fill. [`FindError::Blind`] when a boundary rule that
/// runs would see nothing.
pub fn find<'a>(
    enabled: &[EnabledRule],
    sources: &'a [Source],
    layers: Option<&'a LayerMap>,
    files: &[String],
    aliased: &[Tsconfig],
) -> Result<Found<'a>, FindError> {
    let mut compiled: Vec<(EnabledRule, Vec<(Language, Pattern)>)> = Vec::new();
    for entry in enabled {
        // A rule of another kind finds its findings elsewhere.
        let RuleKind::Pattern(patterns) = entry.rule.kind else {
            continue;
        };
        let patterns = patterns
            .iter()
            .map(|pattern: &LanguagePattern| Ok((pattern.language, pattern.compile()?)))
            .collect::<Result<Vec<_>, PatternError>>()?;
        compiled.push((*entry, patterns));
    }

    let mut findings = Vec::new();
    for source in sources {
        for (entry, patterns) in &compiled {
            for (_, pattern) in patterns
                .iter()
                .filter(|(language, _)| *language == source.language)
            {
                let found = pattern.find(&source.text);
                if found.is_empty() {
                    continue;
                }
                // A pattern rule fills no gap, so its words must name none.
                let words = FilledWords::fill(entry.rule, &[])?;
                findings.extend(found.into_iter().map(|found| Finding {
                    rule: entry.rule,
                    level: entry.level,
                    words: words.clone(),
                    path: &source.path,
                    line: found.line,
                    column: found.column,
                    width: found.width,
                    line_text: source.line(found.line),
                    fingerprint: Fingerprint::of(
                        entry.rule.id,
                        &source.path,
                        found.function.as_deref(),
                        &found.code,
                    ),
                    allow_reason: None,
                }));
            }
        }
    }
    let boundary = boundary::find(enabled, sources, layers, files, aliased)?;
    findings.extend(boundary.findings);
    let mut findings = allow::apply(sources, enabled, findings)?;
    findings.sort_by(|a, b| {
        (a.path, a.line, a.rule.id, a.column).cmp(&(b.path, b.line, b.rule.id, b.column))
    });
    Ok(Found {
        findings,
        lines: boundary.lines,
    })
}

/// What [`find`] gives: the findings, and the lines for stderr about what the boundary rules
/// could not see.
#[derive(Debug)]
pub struct Found<'a> {
    pub findings: Vec<Finding<'a>>,
    pub lines: Vec<String>,
}

/// Why [`find`] gives no findings.
#[derive(Debug, PartialEq, Eq)]
pub enum FindError {
    /// A defect in a rule of proctor.
    Broken(CheckError),
    /// A boundary rule that the repository asked for would see nothing. The message names the
    /// key of the configuration file at fault.
    Blind(String),
}

impl From<CheckError> for FindError {
    fn from(error: CheckError) -> Self {
        Self::Broken(error)
    }
}

impl From<PatternError> for FindError {
    fn from(error: PatternError) -> Self {
        Self::Broken(error.into())
    }
}

impl From<GapError> for FindError {
    fn from(error: GapError) -> Self {
        Self::Broken(error.into())
    }
}

impl From<Stop> for FindError {
    fn from(stop: Stop) -> Self {
        match stop {
            Stop::Gap(error) => error.into(),
            Stop::Blind(message) => Self::Blind(message),
        }
    }
}

#[cfg(test)]
mod tests {
    //! A unit test of a pure function: the order of findings cannot be seen through the
    //! binary with one rule, because the files and the matches already arrive in order.

    use super::*;
    use crate::rules::{REGISTRY, RuleSpec};

    /// R1 under another slug, so one file gives two rules that match the same lines.
    const EARLIER_RULE: RuleSpec = RuleSpec {
        id: "a-rule-that-sorts-first",
        ..crate::rules::no_swallowed_error::rule::RULE
    };

    fn source(path: &str, text: &str) -> Source {
        Source {
            path: path.to_owned(),
            language: Language::Rust,
            text: text.to_owned(),
        }
    }

    #[test]
    fn a_pack_note_is_one_line_on_stderr_in_every_format_but_agent() {
        let notes = [
            "proctor: core is at edition 2 and you reviewed edition 1.".to_owned(),
            "proctor: packs.other.reviewed is 4, and this proctor's other is at edition 1"
                .to_owned(),
        ];

        for format in [Format::Full, Format::Concise, Format::Jsonl, Format::Sarif] {
            assert_eq!(
                notes_text(format, &notes),
                "proctor: core is at edition 2 and you reviewed edition 1.\nproctor: packs.other.reviewed is 4, and this proctor's other is at edition 1\n",
                "{format:?}"
            );
        }
        assert_eq!(notes_text(Format::Agent, &notes), "");
    }

    #[test]
    fn an_allow_suppresses_the_findings_of_the_rule_it_names_and_no_other_rule() {
        let sources = [source(
            "src/a.rs",
            "fn f(r: Result<(), E>) {\n    // proctor: allow no-swallowed-error: the cache may miss\n    r.ok();\n}\n",
        )];
        let enabled = [
            EnabledRule {
                rule: &REGISTRY[0],
                level: Level::Required,
                on_trial: false,
            },
            EnabledRule {
                rule: &EARLIER_RULE,
                level: Level::Required,
                on_trial: false,
            },
        ];

        let found = find(&enabled, &sources, None, &[], &[])
            .expect("the patterns parse")
            .findings;

        let allowed: Vec<(&str, bool)> = found
            .iter()
            .map(|finding| (finding.rule.id, finding.is_allowed()))
            .collect();
        assert_eq!(
            allowed,
            [
                ("a-rule-that-sorts-first", false),
                ("no-swallowed-error", true)
            ]
        );
    }

    #[test]
    fn findings_come_out_by_file_then_line_then_rule_whatever_the_order_of_the_input() {
        let swallows =
            "fn f(r: Result<(), E>) {\n    r.ok();\n}\nfn g(r: Result<(), E>) {\n    r.ok();\n}\n";
        // Not in path order, and the rules are not in the order of their slugs.
        let sources = [source("src/z.rs", swallows), source("src/a.rs", swallows)];
        let enabled = [
            EnabledRule {
                rule: &REGISTRY[0],
                level: Level::Required,
                on_trial: false,
            },
            EnabledRule {
                rule: &EARLIER_RULE,
                level: Level::Flagged,
                on_trial: false,
            },
        ];

        let found = find(&enabled, &sources, None, &[], &[])
            .expect("the patterns parse")
            .findings;

        let order: Vec<(&str, usize, &str)> = found
            .iter()
            .map(|finding| (finding.path, finding.line, finding.rule.id))
            .collect();
        assert_eq!(
            order,
            [
                ("src/a.rs", 2, "a-rule-that-sorts-first"),
                ("src/a.rs", 2, "no-swallowed-error"),
                ("src/a.rs", 5, "a-rule-that-sorts-first"),
                ("src/a.rs", 5, "no-swallowed-error"),
                ("src/z.rs", 2, "a-rule-that-sorts-first"),
                ("src/z.rs", 2, "no-swallowed-error"),
                ("src/z.rs", 5, "a-rule-that-sorts-first"),
                ("src/z.rs", 5, "no-swallowed-error"),
            ]
        );
    }
}

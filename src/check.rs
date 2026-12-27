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

use crate::alias::AliasMap;
use crate::allow;
use crate::boundary::{self, Aliases, Stop};
use crate::config::{self, EnabledRule, Environment};
use crate::finding::{Finding, Fingerprint, Level};
use crate::language::Language;
use crate::layers::{LAYERS_KEY, LayerMap};
use crate::log;
use crate::output::{self, Format};
use crate::paths::{ExcludedPaths, TestPaths};
use crate::pattern::{LanguagePattern, Match, Pattern, PatternError};
use crate::rules::{LIMIT_GAP, Measure, RuleKind};
use crate::thresholds::Thresholds;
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
    let checked = languages_of(sources.iter().map(|source| source.language));
    let rules = settings.rules(&checked);
    let aliases = read_aliases(&top_level, &settings, &rules, &sources, &files);
    let found = match find(
        &rules,
        &sources,
        &settings.test_paths,
        settings.layers.as_ref(),
        &files,
        &aliases,
        &settings.thresholds,
    ) {
        Ok(found) => found,
        Err(FindError::Broken(error)) => return Report::failed(&error),
        Err(FindError::Tsconfig(message)) => return Report::failed(&message),
        Err(FindError::Blind(message)) => {
            return Report::failed(&config::config_error(
                &config::repository_file(&top_level),
                &message,
            ));
        }
    };
    let findings = found.findings;
    let notes: Vec<String> = settings
        .notes(&checked)
        .into_iter()
        .chain(found.lines)
        .collect();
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

/// The aliases of the TypeScript files in layers, from the `tsconfig*.json` files that govern
/// them (docs/design/ts-aliases.md). Nothing is read when no boundary rule of `rules`, the rules
/// that run, follows imports, or when the repository has no layer map. `check.exclude` does not
/// apply to a `tsconfig`: it is not a source file. A file that cannot be read gives
/// [`Aliases::Stopped`]: whether that stops the run depends on the rules, and the boundary
/// rules decide.
fn read_aliases(
    top_level: &Path,
    settings: &config::CheckConfig,
    rules: &[EnabledRule],
    sources: &[Source],
    files: &[String],
) -> Aliases {
    let Some(map) = &settings.layers else {
        return Aliases::default();
    };
    if !boundary::follows_imports(rules) {
        return Aliases::default();
    }
    let typescript = boundary::typescript_files_in_layers(map, sources);
    let file_set: BTreeSet<String> = files.iter().cloned().collect();
    match AliasMap::read(&typescript, &file_set, |path| {
        fs::read(top_level.join(path))
    }) {
        Ok(aliases) => Aliases::Known(aliases),
        Err(error) => Aliases::Stopped(error.to_string()),
    }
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

/// The checked files of `files` (from [`committable_files`]), each with its language: a file
/// in a language that proctor parses, less the files that match `exclude`. They keep the order
/// of `files`.
pub fn checked_files<'a>(
    files: &'a [String],
    exclude: &'a ExcludedPaths,
) -> impl Iterator<Item = (&'a String, Language)> + 'a {
    files
        .iter()
        .filter_map(|path| Language::of_path(path).map(|language| (path, language)))
        .filter(|(path, _)| !exclude.matches(path))
}

/// The languages of `checked`, the languages of the checked files, each once, in the order
/// that they first come. A rule on trial whose languages are not among them does not run
/// (docs/design/language-rules.md, "The policy").
#[must_use]
pub fn languages_of(checked: impl IntoIterator<Item = Language>) -> Vec<Language> {
    let mut languages = Vec::new();
    for language in checked {
        if !languages.contains(&language) {
            languages.push(language);
        }
    }
    languages
}

/// The checked files of `files` (from [`committable_files`]), read: the files that a rule can
/// check ([`checked_files`]). The result keeps the order of `files`.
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
    for (path, language) in checked_files(files, exclude) {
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
/// Each pattern is parsed once, and only when a source has its language. A measure rule counts in each source of its languages, against
/// its threshold in `thresholds`, or its default threshold when `thresholds` has no line for it.
/// A rule that skips test code does not run on a source that `test_paths` matches. A rule keyed
/// on a role runs only on the sources in the layers of `layers` that have its role. The boundary rules judge the imports of the sources
/// against `layers`, the layer map, with `files` (from [`committable_files`]) as the files
/// that an import can name, and `aliases` as what the `tsconfig` files say about the imports of
/// TypeScript files (`boundary::find`).
///
/// # Errors
///
/// [`FindError::Broken`] when a rule's pattern does not parse, in a language that a source has
/// (a pattern of a language that no source has is not compiled, so it gives no error), or when
/// the words of a rule name a gap that its findings do not fill. [`FindError::Blind`] when a
/// boundary rule, or a rule keyed on a role, that the repository asked for would see nothing.
pub fn find<'a>(
    enabled: &[EnabledRule],
    sources: &'a [Source],
    test_paths: &TestPaths,
    layers: Option<&'a LayerMap>,
    files: &[String],
    aliases: &Aliases,
    thresholds: &Thresholds,
) -> Result<Found<'a>, FindError> {
    // A pattern in a language that no source has runs on nothing, and its parse is the most of the
    // time that a check of one language takes.
    let mut languages: Vec<Language> = Vec::new();
    for source in sources {
        if !languages.contains(&source.language) {
            languages.push(source.language);
        }
    }
    let mut ready: Vec<(EnabledRule, Ready)> = Vec::new();
    for entry in enabled {
        let prepared = match entry.rule.kind {
            RuleKind::Pattern(patterns) => Ready::Patterns(
                patterns
                    .iter()
                    .filter(|pattern| languages.contains(&pattern.language))
                    .map(|pattern: &LanguagePattern| Ok((pattern.language, pattern.compile()?)))
                    .collect::<Result<Vec<_>, PatternError>>()?,
            ),
            RuleKind::Measure(measure) => Ready::Measure(measure),
            // A rule of another kind finds its findings elsewhere.
            RuleKind::Boundary(_) | RuleKind::Allow => continue,
        };
        sees_its_role(entry, sources, layers, files)?;
        ready.push((*entry, prepared));
    }

    let mut findings = Vec::new();
    for source in sources {
        let test_code = test_paths.matches(&source.path);
        let role = layers
            .and_then(|map| map.layer_of(&source.path))
            .and_then(|layer| layer.role);
        for (entry, prepared) in &ready {
            if test_code && entry.rule.skips_test_code {
                continue;
            }
            if entry.rule.role.is_some_and(|wanted| role != Some(wanted)) {
                continue;
            }
            findings.extend(match prepared {
                Ready::Patterns(patterns) => pattern_findings(entry, source, patterns)?,
                Ready::Measure(measure) => measure_findings(entry, source, *measure, thresholds)?,
            });
        }
    }
    let boundary = boundary::find(enabled, sources, layers, files, aliases)?;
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

/// A rule of [`find`] made ready to run on each source: a pattern rule with its patterns parsed
/// once, or a measure rule.
enum Ready {
    Patterns(Vec<(Language, Pattern)>),
    Measure(Measure),
}

/// The findings of the patterns of a pattern rule that are for the language of `source`.
fn pattern_findings<'a>(
    entry: &EnabledRule,
    source: &'a Source,
    patterns: &[(Language, Pattern)],
) -> Result<Vec<Finding<'a>>, FindError> {
    let mut findings = Vec::new();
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
        findings.extend(
            found
                .into_iter()
                .map(|found| finding_at(entry, source, words.clone(), &found)),
        );
    }
    Ok(findings)
}

/// The findings of a measure rule in `source`: none when the rule does not count in its language.
/// The count is against the threshold in `thresholds`, or the default of the rule.
fn measure_findings<'a>(
    entry: &EnabledRule,
    source: &'a Source,
    measure: Measure,
    thresholds: &Thresholds,
) -> Result<Vec<Finding<'a>>, FindError> {
    if !measure.languages.contains(&source.language) {
        return Ok(Vec::new());
    }
    let threshold = thresholds.of(entry.rule, measure);
    let limit = threshold.to_string();
    let mut findings = Vec::new();
    for measured in (measure.find)(source.language, &source.text, threshold) {
        let count = measured.count.to_string();
        let words = FilledWords::fill(
            entry.rule,
            &[(measure.count_gap, &count), (LIMIT_GAP, &limit)],
        )?;
        findings.push(finding_at(entry, source, words, &measured.at));
    }
    Ok(findings)
}

/// The finding of `entry` in `source` at `found`, with the words `words`.
fn finding_at<'a>(
    entry: &EnabledRule,
    source: &'a Source,
    words: FilledWords,
    found: &Match,
) -> Finding<'a> {
    Finding {
        rule: entry.rule,
        level: entry.level_in(source.language),
        words,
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
    }
}

/// Check the two rows of "A rule that would see nothing" for a rule keyed on a role
/// (docs/design/layer-keyed-rules.md, "When no layer has the role"): no layer of `layers` has
/// the role, or `check.exclude` skips every file of `files` in those layers that a rule could
/// read, so no file of `sources` is in them. A rule with no role, and a rule on trial, never
/// stop the run. A layer of the role whose files are all in languages that proctor does not
/// read is not an error: no `check.exclude` hid them.
fn sees_its_role(
    entry: &EnabledRule,
    sources: &[Source],
    layers: Option<&LayerMap>,
    files: &[String],
) -> Result<(), FindError> {
    let Some(role) = entry.rule.role else {
        return Ok(());
    };
    if entry.on_trial {
        return Ok(());
    }
    let word = role.word();
    let with_role: Vec<&str> = layers
        .iter()
        .flat_map(|map| &map.layers)
        .filter(|layer| layer.role == Some(role))
        .map(|layer| layer.name.as_str())
        .collect();
    if with_role.is_empty() {
        return Err(FindError::Blind(format!(
            "{LAYERS_KEY}: {} runs, and no layer is the {word}: name a layer {word}, or give one role = \"{word}\"",
            entry.rule.id
        )));
    }
    let in_role = |path: &str| {
        layers
            .and_then(|map| map.layer_of(path))
            .is_some_and(|layer| layer.role == Some(role))
    };
    if sources.iter().any(|source| in_role(&source.path)) {
        return Ok(());
    }
    let excluded = files
        .iter()
        .any(|file| Language::of_path(file).is_some() && in_role(file));
    if excluded {
        return Err(FindError::Blind(format!(
            "{}.{}: it skips every file of the layers that are the {word} ({}), so {} runs and reads nothing; let {0}.{1} keep a file of the {word}, or give role = \"{word}\" to a layer whose files are checked",
            config::CHECK_KEY,
            config::EXCLUDE_KEY,
            with_role.join(", "),
            entry.rule.id
        )));
    }
    Ok(())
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
    /// A boundary rule, or a rule keyed on a role, that the repository asked for would see
    /// nothing. The message names the key of the configuration file at fault.
    Blind(String),
    /// A `tsconfig*.json` that the TypeScript imports depend on cannot be read, or sets
    /// `"paths"` outside the chain that proctor reads. The message names the file and what is
    /// wrong. It is about a build file, so it does not name the configuration file.
    Tsconfig(String),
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
            Stop::Tsconfig(message) => Self::Tsconfig(message),
        }
    }
}

#[cfg(test)]
mod tests {
    //! A unit test of a pure function: the order of findings cannot be seen through the
    //! binary with one rule, because the files and the matches already arrive in order.

    use super::*;
    use crate::layers::Role;
    use crate::rules::{LanguageEdition, Membership, REGISTRY, RuleSpec};

    /// R1 under another slug, so one file gives two rules that match the same lines.
    const EARLIER_RULE: RuleSpec = RuleSpec {
        id: "a-rule-that-sorts-first",
        ..crate::rules::no_swallowed_error::rule::RULE
    };

    /// The default test paths.
    fn test_paths() -> TestPaths {
        TestPaths::new(&[], &[]).expect("the default list compiles")
    }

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
                reviewed: None,
            },
            EnabledRule {
                rule: &EARLIER_RULE,
                level: Level::Required,
                on_trial: false,
                reviewed: None,
            },
        ];

        let found = find(
            &enabled,
            &sources,
            &test_paths(),
            None,
            &[],
            &Aliases::default(),
            &Thresholds::default(),
        )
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

    /// R1 as if it skipped test code: no rule of the registry skips it yet, so the skip is
    /// proved with this rule (docs/design/values-and-secrets.md, § The work, ticket 1). It keeps
    /// the slug of R1, so an `allow` comment can name it.
    const R1_THAT_SKIPS_TEST_CODE: RuleSpec = RuleSpec {
        skips_test_code: true,
        ..crate::rules::no_swallowed_error::rule::RULE
    };

    /// `rule` at `required`, named in `[rules]`.
    fn required(rule: &'static RuleSpec) -> EnabledRule {
        EnabledRule {
            rule,
            level: Level::Required,
            on_trial: false,
            reviewed: None,
        }
    }

    /// The (path, rule) of each finding of `enabled` over `sources`, with `test_paths`.
    fn found_in<'a>(
        enabled: &[EnabledRule],
        sources: &'a [Source],
        test_paths: &TestPaths,
    ) -> Vec<(&'a str, &'static str)> {
        find(
            enabled,
            sources,
            test_paths,
            None,
            &[],
            &Aliases::default(),
            &Thresholds::default(),
        )
        .expect("the patterns parse")
        .findings
        .iter()
        .map(|finding| (finding.path, finding.rule.id))
        .collect()
    }

    const SWALLOWS: &str = "fn f(r: Result<(), E>) {\n    r.ok();\n}\n";

    #[test]
    fn a_rule_that_skips_test_code_gives_no_finding_under_a_test_path_and_other_rules_still_run_there()
     {
        let sources = [
            source("src/keys.rs", SWALLOWS),
            source("src/tests.rs", SWALLOWS),
            source("tests/keys.rs", SWALLOWS),
        ];
        let enabled = [required(&R1_THAT_SKIPS_TEST_CODE), required(&EARLIER_RULE)];

        assert_eq!(
            found_in(&enabled, &sources, &test_paths()),
            [
                ("src/keys.rs", "a-rule-that-sorts-first"),
                ("src/keys.rs", "no-swallowed-error"),
                ("src/tests.rs", "a-rule-that-sorts-first"),
                ("tests/keys.rs", "a-rule-that-sorts-first"),
            ]
        );
    }

    #[test]
    fn a_rule_that_skips_test_code_follows_the_globs_that_the_repository_adds_and_drops() {
        let sources = [
            source("fixtures/keys.rs", SWALLOWS),
            source("spec/keys.rs", SWALLOWS),
            source("src/test/keys.rs", SWALLOWS),
        ];
        let paths = TestPaths::new(&["spec/**".to_owned()], &["**/fixtures/**".to_owned()])
            .expect("the globs compile");

        assert_eq!(
            found_in(&[required(&R1_THAT_SKIPS_TEST_CODE)], &sources, &paths),
            [("fixtures/keys.rs", "no-swallowed-error")]
        );
    }

    #[test]
    fn an_allow_for_a_rule_that_skips_test_code_in_a_file_under_a_test_path_suppresses_nothing() {
        let sources = [source(
            "src/test/keys.rs",
            "fn f(r: Result<(), E>) {\n    // proctor: allow no-swallowed-error: the cache may miss\n    r.ok();\n}\n",
        )];

        assert_eq!(
            found_in(
                &[required(&R1_THAT_SKIPS_TEST_CODE)],
                &sources,
                &test_paths()
            ),
            [("src/test/keys.rs", "allow-suppresses-nothing")]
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
                reviewed: None,
            },
            EnabledRule {
                rule: &EARLIER_RULE,
                level: Level::Flagged,
                on_trial: false,
                reviewed: None,
            },
        ];

        let found = find(
            &enabled,
            &sources,
            &test_paths(),
            None,
            &[],
            &Aliases::default(),
            &Thresholds::default(),
        )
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

    /// Java joins a rule at edition 4 of its pack.
    static JAVA_AT_4: &[LanguageEdition] = &[LanguageEdition {
        language: Language::Java,
        edition: 4,
    }];

    /// L3 as if Java joined it at edition 4: L3 reads the names of Java imports today, so it
    /// gives a boundary finding in a Java file and in a TypeScript file.
    const L3_WITH_LATER_JAVA: RuleSpec = RuleSpec {
        membership: Some(Membership {
            pack: "layers",
            edition: 3,
            recommended: Level::Required,
            later_languages: JAVA_AT_4,
        }),
        ..crate::rules::no_banned_package_import::rule::RULE
    };

    /// R1 as if Java joined it at edition 4.
    const R1_WITH_LATER_JAVA: RuleSpec = RuleSpec {
        membership: Some(Membership {
            pack: "core",
            edition: 1,
            recommended: Level::Required,
            later_languages: JAVA_AT_4,
        }),
        ..crate::rules::no_swallowed_error::rule::RULE
    };

    /// The rule at `required`, turned on by its pack in a repository that reviewed `reviewed`.
    fn reviewed_at(rule: &'static RuleSpec, reviewed: u32) -> EnabledRule {
        EnabledRule {
            rule,
            level: Level::Required,
            on_trial: false,
            reviewed: Some(reviewed),
        }
    }

    /// The (path, level) of each finding of `enabled` over `sources`.
    fn levels<'a>(
        enabled: &[EnabledRule],
        sources: &'a [Source],
        map: Option<&'a LayerMap>,
    ) -> Vec<(&'a str, Level)> {
        find(
            enabled,
            sources,
            &test_paths(),
            map,
            &[],
            &Aliases::default(),
            &Thresholds::default(),
        )
        .expect("the rules run")
        .findings
        .iter()
        .map(|finding| (finding.path, finding.level))
        .collect()
    }

    #[test]
    fn a_boundary_finding_in_a_language_on_trial_is_report_only_and_in_another_language_is_not() {
        let map = LayerMap::from_value(
            &toml::from_str::<toml::Value>(
                "[domain]\npaths = [\"src/**\"]\nmay-import = []\nbanned-packages = [\"org.springframework\", \"express\"]\n",
            )
            .expect("the map is TOML"),
        )
        .expect("the map is valid");
        let sources = [
            Source {
                path: "src/Gift.java".to_owned(),
                language: Language::Java,
                text: "import org.springframework.web.Controller;\n".to_owned(),
            },
            Source {
                path: "src/gift.ts".to_owned(),
                language: Language::TypeScript,
                text: "import express from \"express\";\n".to_owned(),
            },
        ];

        assert_eq!(
            levels(&[reviewed_at(&L3_WITH_LATER_JAVA, 3)], &sources, Some(&map)),
            [
                ("src/Gift.java", Level::ReportOnly),
                ("src/gift.ts", Level::Required)
            ]
        );
        assert_eq!(
            levels(&[reviewed_at(&L3_WITH_LATER_JAVA, 4)], &sources, Some(&map)),
            [
                ("src/Gift.java", Level::Required),
                ("src/gift.ts", Level::Required)
            ]
        );
    }

    #[test]
    fn a_pattern_finding_in_a_language_on_trial_is_report_only_and_in_another_language_is_not() {
        let sources = [
            source("src/a.rs", "fn f(r: Result<(), E>) {\n    r.ok();\n}\n"),
            Source {
                path: "src/A.java".to_owned(),
                language: Language::Java,
                text: "class A {\n    void f() {\n        try {\n            g();\n        } catch (Exception e) {\n        }\n    }\n}\n".to_owned(),
            },
        ];

        assert_eq!(
            levels(&[reviewed_at(&R1_WITH_LATER_JAVA, 3)], &sources, None),
            [
                ("src/A.java", Level::ReportOnly),
                ("src/a.rs", Level::Required)
            ]
        );
    }

    /// R1 as if it were keyed on the role `domain`: no rule of the registry names a role yet, so
    /// the role filter is proved with this rule (docs/design/layer-keyed-rules.md, "How we'll
    /// know it works", test 8).
    const R1_IN_THE_DOMAIN: RuleSpec = RuleSpec {
        id: "a-rule-keyed-on-the-domain",
        role: Some(Role::Domain),
        ..crate::rules::no_swallowed_error::rule::RULE
    };

    /// The layer map of the `[layers]` table `toml`.
    fn layer_map(toml: &str) -> LayerMap {
        LayerMap::from_value(&toml::from_str::<toml::Value>(toml).expect("the map is TOML"))
            .expect("the map is valid")
    }

    /// The paths of `sources`, as the files that git would commit.
    fn paths_of(sources: &[Source]) -> Vec<String> {
        sources.iter().map(|source| source.path.clone()).collect()
    }

    /// The (path, rule) of each finding of `enabled` over `sources`, with `map` and `files`, or
    /// the message of the error that stops the run.
    fn found_with_map<'a>(
        enabled: &[EnabledRule],
        sources: &'a [Source],
        map: Option<&'a LayerMap>,
        files: &[String],
    ) -> Result<Vec<(&'a str, &'static str)>, FindError> {
        find(
            enabled,
            sources,
            &test_paths(),
            map,
            files,
            &Aliases::default(),
            &Thresholds::default(),
        )
        .map(|found| {
            found
                .findings
                .iter()
                .map(|finding| (finding.path, finding.rule.id))
                .collect()
        })
    }

    /// `rule` on trial in its pack.
    fn on_trial(rule: &'static RuleSpec) -> EnabledRule {
        EnabledRule {
            on_trial: true,
            ..required(rule)
        }
    }

    #[test]
    fn a_rule_keyed_on_the_domain_runs_only_on_the_files_of_the_layers_that_have_the_role() {
        // `model` has the role by its key. `domain` has it by its name, also when another layer
        // has the key: the default by name only adds. `web` has no role, and `src/main.rs` is
        // in no layer.
        let map = layer_map(
            "[model]\npaths = [\"src/model/**\"]\nmay-import = []\nrole = \"domain\"\n\n[domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[web]\npaths = [\"src/web/**\"]\nmay-import = \"any\"\n",
        );
        let sources = [
            source("src/domain/b.rs", SWALLOWS),
            source("src/main.rs", SWALLOWS),
            source("src/model/a.rs", SWALLOWS),
            source("src/web/c.rs", SWALLOWS),
        ];
        let enabled = [required(&R1_IN_THE_DOMAIN), required(&EARLIER_RULE)];

        assert_eq!(
            found_with_map(&enabled, &sources, Some(&map), &paths_of(&sources)),
            Ok(vec![
                ("src/domain/b.rs", "a-rule-keyed-on-the-domain"),
                ("src/domain/b.rs", "a-rule-that-sorts-first"),
                ("src/main.rs", "a-rule-that-sorts-first"),
                ("src/model/a.rs", "a-rule-keyed-on-the-domain"),
                ("src/model/a.rs", "a-rule-that-sorts-first"),
                ("src/web/c.rs", "a-rule-that-sorts-first"),
            ])
        );
    }

    #[test]
    fn a_layer_named_domain_in_any_letter_case_with_no_role_key_has_the_role() {
        let map = layer_map(
            "[Domain]\npaths = [\"src/Domain/**\"]\nmay-import = []\n\n[web]\npaths = [\"src/web/**\"]\nmay-import = \"any\"\n",
        );
        let sources = [
            source("src/Domain/money.rs", SWALLOWS),
            source("src/web/c.rs", SWALLOWS),
        ];

        assert_eq!(
            found_with_map(
                &[required(&R1_IN_THE_DOMAIN)],
                &sources,
                Some(&map),
                &paths_of(&sources)
            ),
            Ok(vec![("src/Domain/money.rs", "a-rule-keyed-on-the-domain")])
        );
    }

    /// The error of a rule keyed on the domain that runs where no layer is the domain.
    const NO_DOMAIN: &str = "layers: a-rule-keyed-on-the-domain runs, and no layer is the domain: name a layer domain, or give one role = \"domain\"";

    #[test]
    fn a_rule_keyed_on_the_domain_with_no_layer_map_stops_the_run_and_names_the_rule_and_the_role()
    {
        let sources = [source("src/model/a.rs", SWALLOWS)];

        assert_eq!(
            found_with_map(
                &[required(&R1_IN_THE_DOMAIN)],
                &sources,
                None,
                &paths_of(&sources)
            ),
            Err(FindError::Blind(NO_DOMAIN.to_owned()))
        );
    }

    #[test]
    fn a_rule_keyed_on_the_domain_where_no_layer_is_the_domain_stops_the_run() {
        // A layer whose name only holds the word is not the domain.
        let map = layer_map(
            "[orders-domain]\npaths = [\"src/orders/**\"]\nmay-import = []\n\n[web]\npaths = [\"src/web/**\"]\nmay-import = \"any\"\n",
        );
        let sources = [
            source("src/orders/a.rs", SWALLOWS),
            source("src/web/c.rs", SWALLOWS),
        ];

        assert_eq!(
            found_with_map(
                &[required(&R1_IN_THE_DOMAIN)],
                &sources,
                Some(&map),
                &paths_of(&sources)
            ),
            Err(FindError::Blind(NO_DOMAIN.to_owned()))
        );
    }

    #[test]
    fn a_rule_keyed_on_the_domain_where_check_exclude_skips_every_file_of_the_domain_stops_the_run()
    {
        let map = layer_map(
            "[model]\npaths = [\"src/model/**\"]\nmay-import = []\nrole = \"domain\"\n\n[domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[web]\npaths = [\"src/web/**\"]\nmay-import = \"any\"\n",
        );
        // `check.exclude` skipped the two files of the domain, so they are not sources.
        let sources = [source("src/web/c.rs", SWALLOWS)];
        let files = [
            "src/domain/b.rs".to_owned(),
            "src/model/a.rs".to_owned(),
            "src/web/c.rs".to_owned(),
        ];

        assert_eq!(
            found_with_map(&[required(&R1_IN_THE_DOMAIN)], &sources, Some(&map), &files),
            Err(FindError::Blind(
                "check.exclude: it skips every file of the layers that are the domain (domain, model), so a-rule-keyed-on-the-domain runs and reads nothing; let check.exclude keep a file of the domain, or give role = \"domain\" to a layer whose files are checked".to_owned()
            ))
        );
    }

    #[test]
    fn a_domain_with_one_checked_file_and_others_under_check_exclude_runs_on_the_checked_file() {
        let map = layer_map(
            "[domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[web]\npaths = [\"src/web/**\"]\nmay-import = \"any\"\n",
        );
        let sources = [
            source("src/domain/b.rs", SWALLOWS),
            source("src/web/c.rs", SWALLOWS),
        ];
        let files = [
            "src/domain/b.rs".to_owned(),
            "src/domain/generated.rs".to_owned(),
            "src/web/c.rs".to_owned(),
        ];

        assert_eq!(
            found_with_map(&[required(&R1_IN_THE_DOMAIN)], &sources, Some(&map), &files),
            Ok(vec![("src/domain/b.rs", "a-rule-keyed-on-the-domain")])
        );
    }

    #[test]
    fn a_domain_whose_files_proctor_does_not_read_is_not_an_error() {
        // A JavaScript file is a source file of the map, and no rule reads it: no
        // `check.exclude` skipped it, so the rule has nothing to say.
        let map = layer_map(
            "[domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[web]\npaths = [\"src/web/**\"]\nmay-import = \"any\"\n",
        );
        let sources = [source("src/web/c.rs", SWALLOWS)];
        let files = ["src/domain/money.js".to_owned(), "src/web/c.rs".to_owned()];

        assert_eq!(
            found_with_map(&[required(&R1_IN_THE_DOMAIN)], &sources, Some(&map), &files),
            Ok(vec![])
        );
    }

    #[test]
    fn a_rule_keyed_on_the_domain_on_trial_never_stops_the_run_and_finds_nothing_outside_the_domain()
     {
        let sources = [source("src/web/c.rs", SWALLOWS)];
        let no_domain = layer_map("[web]\npaths = [\"src/web/**\"]\nmay-import = \"any\"\n");
        let excluded_domain = layer_map(
            "[domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[web]\npaths = [\"src/web/**\"]\nmay-import = \"any\"\n",
        );
        let files = ["src/domain/b.rs".to_owned(), "src/web/c.rs".to_owned()];
        let enabled = [on_trial(&R1_IN_THE_DOMAIN), required(&EARLIER_RULE)];

        for map in [None, Some(&no_domain), Some(&excluded_domain)] {
            assert_eq!(
                found_with_map(&enabled, &sources, map, &files),
                Ok(vec![("src/web/c.rs", "a-rule-that-sorts-first")]),
                "{map:?}"
            );
        }
    }

    /// A rule with one Java pattern that does not parse.
    const BROKEN_IN_JAVA: RuleSpec = RuleSpec {
        id: "a-rule-with-a-broken-java-pattern",
        kind: RuleKind::Pattern(&[LanguagePattern {
            language: Language::Java,
            yaml: "this is not a pattern",
            offending_code: crate::pattern::OffendingCode::Matched,
            shared_utils: None,
        }]),
        ..crate::rules::no_swallowed_error::rule::RULE
    };

    fn found_or_broken(enabled: &[EnabledRule], sources: &[Source]) -> Result<usize, FindError> {
        find(
            enabled,
            sources,
            &test_paths(),
            None,
            &[],
            &Aliases::default(),
            &Thresholds::default(),
        )
        .map(|found| found.findings.len())
    }

    #[test]
    fn a_pattern_in_a_language_that_no_source_has_is_not_compiled_and_one_that_a_source_has_is() {
        let enabled = [required(&BROKEN_IN_JAVA)];
        let java = Source {
            path: "src/A.java".to_owned(),
            language: Language::Java,
            text: "class A {}\n".to_owned(),
        };

        assert_eq!(
            found_or_broken(&enabled, &[source("src/a.rs", SWALLOWS)]),
            Ok(0)
        );
        assert!(matches!(
            found_or_broken(&enabled, &[source("src/a.rs", SWALLOWS), java]),
            Err(FindError::Broken(_))
        ));
    }
}

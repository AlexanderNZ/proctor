//! Finding and reading the configuration: the environment's paths, the git top
//! level, and the two TOML files. Both hold gates. Only the repository file
//! holds the `[rules]` table, which says which rules are on.
//!
//! Nothing here runs a process. The files are read on each call.

use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::finding::Level;
use crate::gate::{ActionClass, BrokenGate, Condition, Gate, GateId, Gates, Opener};
use crate::language::Language;
use crate::layers::{self, LAYERS_KEY, LayerMap, Role};
use crate::paths::{DROP_TEST_PATHS_KEY, ExcludedPaths, TEST_PATHS_KEY, TestPaths};
use crate::rules::{PACKS, PackSpec, REGISTRY, RuleSpec};
use crate::thresholds::{THRESHOLDS_KEY, Thresholds};

/// The environment variables that name a directory. Each is `None` when it is
/// unset or empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Environment {
    pub xdg_config_home: Option<PathBuf>,
    pub xdg_state_home: Option<PathBuf>,
    pub home: Option<PathBuf>,
    pub appdata: Option<PathBuf>,
    pub localappdata: Option<PathBuf>,
}

impl Environment {
    /// The environment of this process.
    #[must_use]
    pub fn from_process() -> Self {
        let directory = |name: &str| -> Option<PathBuf> {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        Self {
            xdg_config_home: directory("XDG_CONFIG_HOME"),
            xdg_state_home: directory("XDG_STATE_HOME"),
            home: directory("HOME"),
            appdata: directory("APPDATA"),
            localappdata: directory("LOCALAPPDATA"),
        }
    }

    /// The user configuration file: `$XDG_CONFIG_HOME/proctor/config.toml`,
    /// else `$HOME/.config/proctor/config.toml`, else `%APPDATA%\proctor\config.toml`.
    /// An `XDG_*` value that is not an absolute path is ignored.
    #[must_use]
    pub fn user_config_file(&self) -> Option<PathBuf> {
        let base = absolute(self.xdg_config_home.as_deref())
            .map(Path::to_path_buf)
            .or_else(|| self.home.as_ref().map(|home| home.join(".config")))
            .or_else(|| self.appdata.clone())?;
        Some(base.join("proctor").join("config.toml"))
    }

    /// The state directory: `$XDG_STATE_HOME`, else `$HOME/.local/state`, else
    /// `%LOCALAPPDATA%`. An `XDG_*` value that is not an absolute path is ignored.
    #[must_use]
    pub fn state_dir(&self) -> Option<PathBuf> {
        absolute(self.xdg_state_home.as_deref())
            .map(Path::to_path_buf)
            .or_else(|| {
                self.home
                    .as_ref()
                    .map(|home| home.join(".local").join("state"))
            })
            .or_else(|| self.localappdata.clone())
    }
}

fn absolute(path: Option<&Path>) -> Option<&Path> {
    path.filter(|path| path.is_absolute())
}

/// The error of a command that needs a repository when `cwd` is in none.
pub const NOT_A_REPOSITORY: &str = "the current folder is not inside a git repository";

/// The nearest directory at or above `cwd` that holds a `.git` entry: a
/// directory for a repository, a file for a linked worktree or a submodule.
/// No git process runs. `cwd` must be an absolute path to a directory.
#[must_use]
pub fn top_level(cwd: &Path) -> Option<PathBuf> {
    if !cwd.is_absolute() || !cwd.is_dir() {
        return None;
    }
    cwd.ancestors()
        .find(|directory| directory.join(".git").exists())
        .map(Path::to_path_buf)
}

/// The repository configuration file of a git top level.
#[must_use]
pub fn repository_file(top_level: &Path) -> PathBuf {
    top_level.join(".proctor").join("config.toml")
}

/// Read the user file and the repository file. A file that does not exist is
/// no error. A gate of the repository file with the same `id` as a gate of the
/// user file replaces it, also when the repository gate is broken.
#[must_use]
pub fn load(user_file: Option<&Path>, repository_file: Option<&Path>) -> Gates {
    let user = user_file
        .map(|file| load_file(file, &[]))
        .unwrap_or_default();
    let repository = repository_file
        .map(|file| load_file(file, REPOSITORY_KEYS))
        .unwrap_or_default();

    let replaced = |id: &GateId| {
        repository.gates.iter().any(|gate| gate.id == *id)
            || repository
                .broken
                .iter()
                .any(|broken| broken.id.as_ref() == Some(id))
    };
    let mut gates = user.gates;
    gates.retain(|gate| !replaced(&gate.id));
    let mut broken = user.broken;
    broken.retain(|gate| !gate.id.as_ref().is_some_and(replaced));
    gates.extend(repository.gates);
    broken.extend(repository.broken);
    Gates { gates, broken }
}

/// The top-level key of the table that turns rules on.
const RULES_KEY: &str = "rules";

/// The top-level key of the table of `check` settings.
pub(crate) const CHECK_KEY: &str = "check";

/// The key of the `[check]` table that lists the files that `check` skips.
pub(crate) const EXCLUDE_KEY: &str = "exclude";

/// The keys of the `[check]` table. This is the one list of them: the check and the message of
/// an unknown key both read it.
const CHECK_KEYS: &[&str] = &[EXCLUDE_KEY, TEST_PATHS_KEY, DROP_TEST_PATHS_KEY];

/// The top-level key of the table that switches packs on.
const PACKS_KEY: &str = "packs";

/// The key of a pack line that gives the ceiling level of the pack.
const PACK_LEVEL_KEY: &str = "level";

/// The key of a pack line that gives the edition that the repository reviewed.
const PACK_REVIEWED_KEY: &str = "reviewed";

/// The top-level keys of the repository file besides `gate`, which this reader
/// does not own. This is the one list of them: the check and the message of an
/// unknown key both read it.
const REPOSITORY_KEYS: &[&str] = &[RULES_KEY, CHECK_KEY, PACKS_KEY, LAYERS_KEY, THRESHOLDS_KEY];

/// Read the gates of one file. `other_keys` are top-level keys, besides `gate`,
/// that the file may hold: another reader owns them.
fn load_file(file: &Path, other_keys: &[&str]) -> Gates {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Gates::default(),
        Err(error) => return broken_file(file, &format!("cannot read the file: {error}")),
    };
    let table: toml::Table = match text.parse() {
        Ok(table) => table,
        Err(error) => return broken_file(file, &error.to_string()),
    };
    if let Some(key) = unknown_top_level_key(&table, other_keys) {
        return broken_file(file, &unknown_key_message(key, other_keys));
    }
    let Some(entries) = table.get("gate") else {
        return Gates::default();
    };
    let Some(entries) = entries.as_array() else {
        return broken_file(file, "`gate` must be an array of tables: write `[[gate]]`");
    };

    let mut loaded = Gates::default();
    for entry in entries {
        match gate_from(entry) {
            Ok(gate) if loaded.gates.iter().any(|other| other.id == gate.id) => {
                loaded.broken.push(BrokenGate {
                    file: file.to_path_buf(),
                    message: format!("the gate id `{}` is used twice", gate.id),
                    id: Some(gate.id),
                    guards: Some(gate.guards),
                    when: gate.when,
                });
            }
            Ok(gate) => loaded.gates.push(gate),
            Err(message) => loaded.broken.push(broken_gate(file, entry, message)),
        }
    }
    loaded
}

/// A top-level key that is not `gate` and not one of `other_keys`.
fn unknown_top_level_key<'a>(table: &'a toml::Table, other_keys: &[&str]) -> Option<&'a str> {
    table
        .keys()
        .map(String::as_str)
        .find(|key| *key != "gate" && !other_keys.contains(key))
}

/// The message for a top-level key that the file may not hold. The tables that
/// it lists come from `other_keys`, so the message cannot differ from the check.
fn unknown_key_message(key: &str, other_keys: &[&str]) -> String {
    let holds = if other_keys.is_empty() {
        "`[[gate]]` tables only".to_owned()
    } else {
        let tables: Vec<String> = other_keys
            .iter()
            .map(|name| format!("`[{name}]`"))
            .collect();
        format!("`[[gate]]` tables and the {} tables", word_list(&tables))
    };
    format!("unknown top-level key `{key}`; the file holds {holds}")
}

/// The words as a list for a message: `a`, `a and b`, `a, b and c`.
pub(crate) fn word_list(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [only] => only.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

fn broken_file(file: &Path, message: &str) -> Gates {
    Gates {
        gates: Vec::new(),
        broken: vec![BrokenGate {
            file: file.to_path_buf(),
            message: message.to_owned(),
            id: None,
            guards: None,
            when: None,
        }],
    }
}

/// A `[[gate]]` table that could not be used. It keeps the parts that can still
/// be read, so the broken gate does not reach beyond where the gate could apply.
fn broken_gate(file: &Path, entry: &toml::Value, message: String) -> BrokenGate {
    let part = |key: &str| entry.get(key).cloned();
    BrokenGate {
        file: file.to_path_buf(),
        message,
        id: part("id").and_then(|id| id.try_into::<GateId>().ok()),
        guards: part("guards").and_then(|guards| guards.try_into::<ActionClass>().ok()),
        when: part("when")
            .and_then(|when| when.try_into::<Condition>().ok())
            .filter(|when| when.validate().is_ok()),
    }
}

/// One `[[gate]]` table as a gate, or the message that says what is wrong.
fn gate_from(entry: &toml::Value) -> Result<Gate, String> {
    let name = entry
        .get("id")
        .and_then(toml::Value::as_str)
        .map_or_else(|| "a gate".to_owned(), |id| format!("the gate `{id}`"));
    let gate: Gate = entry
        .clone()
        .try_into()
        .map_err(|error: toml::de::Error| format!("{name}: {}", error.message()))?;
    if let Some(when) = &gate.when {
        when.validate()
            .map_err(|message| format!("{name}: {message}"))?;
    }
    match &gate.opens_on {
        Opener::Command(words) if words.is_empty() => Err(format!(
            "{name}: `opens-on.command` must hold at least one word"
        )),
        Opener::Read(files) if files.is_empty() => Err(format!(
            "{name}: `opens-on.read` must hold at least one file"
        )),
        Opener::Command(_) | Opener::Read(_) => Ok(gate),
    }
}

/// A rule that runs, and the level it runs at.
#[derive(Debug, Clone, Copy)]
pub struct EnabledRule {
    pub rule: &'static RuleSpec,
    pub level: Level,
    /// True when the rule runs on trial: its pack is on, and the rule joined the pack after
    /// the edition that the repository reviewed (docs/design/packs.md, "A rule that arrives
    /// later"). A rule on trial never stops the run (docs/design/layers.md, "A rule that would
    /// see nothing").
    pub on_trial: bool,
    /// The edition of the rule's pack that the repository reviewed, when the pack turns the
    /// rule on; `None` when a `[rules]` line names the rule. A language of the rule that joined
    /// the pack after this edition runs on trial (docs/design/java-imports.md, "The trial").
    pub reviewed: Option<u32>,
}

impl EnabledRule {
    /// The level of a finding of the rule in a file of `language`: `report-only` when the
    /// language joined the rule's pack after the edition that the repository reviewed, and the
    /// level of the rule otherwise. A `[rules]` line that names the rule gives its own level
    /// in every language.
    #[must_use]
    pub fn level_in(self, language: Language) -> Level {
        if languages_on_trial(self.rule, self.reviewed).any(|on_trial| on_trial == language) {
            Level::ReportOnly
        } else {
            self.level
        }
    }
}

/// The languages of `rule` that joined its pack after `reviewed`, the edition that the
/// repository reviewed, or none when `reviewed` is `None`: a `[rules]` line names the rule.
fn languages_on_trial(rule: &RuleSpec, reviewed: Option<u32>) -> impl Iterator<Item = Language> {
    reviewed
        .zip(rule.membership)
        .into_iter()
        .flat_map(|(reviewed, membership)| membership.languages_after(reviewed))
}

/// One entry of what runs on trial in a pack: a whole rule, or one language of a rule
/// (docs/design/java-imports.md, "The trial").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trial {
    /// The slug of the rule.
    pub rule: &'static str,
    /// The language on trial, or `None` when the whole rule is on trial.
    pub language: Option<Language>,
}

/// A pack that the repository switched on: one line of the `[packs]` table.
#[derive(Debug, Clone, Copy)]
pub struct PackSwitch {
    pub pack: &'static PackSpec,
    /// The ceiling: each rule of the pack runs at the lower of this level and its own
    /// recommended level.
    pub level: Level,
    /// The edition of the pack that the repository last looked at, as the file has it.
    pub reviewed: u32,
}

/// What the repository file says to `proctor check`.
#[derive(Debug)]
pub struct CheckConfig {
    /// The lines of the `[rules]` table.
    named: Vec<RuleLine>,
    /// The packs that the repository switched on, in the order of [`PACKS`].
    pub packs: Vec<PackSwitch>,
    /// The files that `check` skips.
    pub exclude: ExcludedPaths,
    /// Where the test code is: a rule that skips test code does not run on these files.
    pub test_paths: TestPaths,
    /// The layer map, or `None` when the file has no `[layers]` table. The boundary rules
    /// judge imports against it.
    pub layers: Option<LayerMap>,
    /// The thresholds of the `[thresholds]` table: none when the file has no such table, and
    /// each measure rule then counts by its default.
    pub thresholds: Thresholds,
}

/// A repository file whose `[packs]`, `[rules]`, `[check]`, `[layers]` or `[thresholds]` table
/// proctor cannot use.
/// The message names the file, and the key when one is at fault.
#[derive(Debug, PartialEq, Eq)]
pub struct CheckConfigError(String);

impl fmt::Display for CheckConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CheckConfigError {}

/// Read the `[packs]`, `[rules]`, `[check]`, `[layers]` and `[thresholds]` tables of the
/// repository file. A rule
/// that does not run is not in the result: one that no `[rules]` line and no pack
/// that is on turns on, or that a `[rules]` line names as `off`. A missing file turns
/// nothing on. Every name and level is checked, so a typo never switches a rule off.
///
/// # Errors
///
/// A [`CheckConfigError`] when the file cannot be read or is not TOML, when it
/// holds a top-level key besides `gate`, `rules`, `check`, `packs`, `layers` and `thresholds`,
/// when `rules`
/// or `packs` is not a table, when a key of `rules` is not a rule, when a level of
/// `rules` is not `required`, `flagged`, `report-only` or `off`, when a key of
/// `packs` is not a pack, when a pack line has another key than `level` and
/// `reviewed`, lacks one of them, has a level that is not `required`, `flagged` or
/// `report-only`, or has a `reviewed` that is not a whole number of 1 or more, or
/// when `check` holds a key or a value that proctor does not know, or when `layers` holds
/// a map that [`LayerMap::from_value`] refuses, or when `thresholds` holds a table that
/// [`Thresholds::from_value`] refuses.
pub fn check_config(repository_file: &Path) -> Result<CheckConfig, CheckConfigError> {
    let error = |message: String| config_error(repository_file, &message);
    let Some(table) = read_table(repository_file)? else {
        let CheckTable {
            exclude,
            test_paths,
        } = check_table(None).map_err(error)?;
        return Ok(CheckConfig {
            named: Vec::new(),
            packs: Vec::new(),
            exclude,
            test_paths,
            layers: None,
            thresholds: Thresholds::default(),
        });
    };
    if let Some(key) = unknown_top_level_key(&table, REPOSITORY_KEYS) {
        return Err(error(unknown_key_message(key, REPOSITORY_KEYS)));
    }

    let CheckTable {
        exclude,
        test_paths,
    } = check_table(table.get(CHECK_KEY)).map_err(error)?;
    let named = named_rules(table.get(RULES_KEY)).map_err(error)?;
    let packs = pack_switches(table.get(PACKS_KEY)).map_err(error)?;
    let layers = table
        .get(LAYERS_KEY)
        .map(LayerMap::from_value)
        .transpose()
        .map_err(error)?;
    let thresholds = table
        .get(THRESHOLDS_KEY)
        .map(Thresholds::from_value)
        .transpose()
        .map_err(error)?
        .unwrap_or_default();
    Ok(CheckConfig {
        named,
        packs,
        exclude,
        test_paths,
        layers,
        thresholds,
    })
}

impl CheckConfig {
    /// The rules that run, in the order of the registry: the rules that a `[rules]` line or a
    /// pack that is on turns on, each at the level that `standing` gives it. `checked` holds
    /// the languages of the checked files of the run: a rule on trial whose languages are not
    /// among them does not run (docs/design/language-rules.md, "The policy").
    #[must_use]
    pub fn rules(&self, checked: &[Language]) -> Vec<EnabledRule> {
        REGISTRY
            .iter()
            .filter_map(|rule| enabled(rule, &self.named, &self.packs, checked))
            .collect()
    }

    /// The notes about the packs for stderr, one line for each pack that needs one
    /// (`pack_notes`), for a run whose checked files have the languages `checked`. They are
    /// text without a line break.
    #[must_use]
    pub fn notes(&self, checked: &[Language]) -> Vec<String> {
        pack_notes(REGISTRY, &self.named, &self.packs, checked)
    }
}

/// One pack as `proctor packs` shows it: whether the repository switched it on, which
/// of its rules are on trial, and which of its rules a `[rules]` line names.
#[derive(Debug, Clone)]
pub struct PackStanding {
    pub pack: &'static PackSpec,
    pub edition: u32,
    /// `Some((level, reviewed))` of the `[packs]` line, as the file has it, or `None` when
    /// the pack is off.
    pub switch: Option<(Level, u32)>,
    /// What of the pack runs on trial: whole rules, and languages of rules, in the order of
    /// the registry.
    pub on_trial: Vec<Trial>,
    /// The `[rules]` lines that name a rule of the pack, in the order of the registry: the
    /// slug, and the level it says, or `None` for `off`.
    pub named: Vec<(&'static str, Option<Level>)>,
}

/// The `[packs]` and `[rules]` tables of the repository file, as `proctor packs` reads them.
#[derive(Debug)]
pub struct PackLines {
    named: Vec<RuleLine>,
    switches: Vec<PackSwitch>,
    /// The layers of the `[layers]` table that have a role, with the role of each.
    pub roles: Vec<(String, Role)>,
}

impl PackLines {
    /// One [`PackStanding`] for each pack, in the order of [`PACKS`], in a repository whose
    /// checked files have the languages `checked`: a rule on trial whose languages are not
    /// among them is not on trial there (docs/design/language-rules.md, "The policy").
    #[must_use]
    pub fn standings(&self, checked: &[Language]) -> Vec<PackStanding> {
        standings(PACKS, REGISTRY, &self.named, &self.switches, checked)
    }
}

/// Read the `[packs]` and `[rules]` tables of the repository file for `proctor packs`, and the
/// roles of the layers. Only those two tables and a `role` key can stop it, because a `here`
/// line read from a broken table would be a guess, and the `found` line of `domain-model` reads
/// the roles. Nothing else in the file does: not an unknown top-level key, not the `[check]`
/// table, and not another key of a layer. A missing file switches nothing on.
///
/// # Errors
///
/// A [`CheckConfigError`], with the words that [`check_config`] gives, when the file cannot
/// be read or is not TOML, when its `rules` or `packs` table is one that `check_config` refuses,
/// or when a layer has a `role` that `check_config` refuses.
pub fn pack_lines(repository_file: &Path) -> Result<PackLines, CheckConfigError> {
    let error = |message: String| config_error(repository_file, &message);
    let table = read_table(repository_file)?.unwrap_or_default();
    let named = named_rules(table.get(RULES_KEY)).map_err(error)?;
    let switches = pack_switches(table.get(PACKS_KEY)).map_err(error)?;
    let roles = table
        .get(LAYERS_KEY)
        .map(layers::roles)
        .transpose()
        .map_err(error)?
        .unwrap_or_default();
    Ok(PackLines {
        named,
        switches,
        roles,
    })
}

/// Read the `check.exclude` globs of the repository file, for `proctor layers draft`. It is the
/// one thing that the draft takes from the file, so nothing else in the file can stop it: not an
/// unknown top-level key, and not a `[layers]`, `[packs]` or `[rules]` table. A missing file
/// excludes nothing.
///
/// # Errors
///
/// A [`CheckConfigError`], with the words that [`check_config`] gives, when the file cannot be
/// read or is not TOML, or when its `check` table is one that `check_config` refuses.
pub fn check_exclude(repository_file: &Path) -> Result<ExcludedPaths, CheckConfigError> {
    let table = read_table(repository_file)?.unwrap_or_default();
    check_table(table.get(CHECK_KEY))
        .map(|check| check.exclude)
        .map_err(|message| config_error(repository_file, &message))
}

/// One [`PackStanding`] for each of `all_packs`, from the lines of the two tables and the
/// rules of `registry`, in a repository whose checked files have the languages `checked`.
pub(crate) fn standings(
    all_packs: &'static [PackSpec],
    registry: &[RuleSpec],
    named: &[RuleLine],
    switches: &[PackSwitch],
    checked: &[Language],
) -> Vec<PackStanding> {
    all_packs
        .iter()
        .map(|pack| {
            let members = || {
                registry.iter().filter(|rule| {
                    rule.membership
                        .is_some_and(|membership| membership.pack == pack.name)
                })
            };
            PackStanding {
                pack,
                edition: pack.edition(registry),
                switch: switches
                    .iter()
                    .find(|switch| switch.pack.name == pack.name)
                    .map(|switch| (switch.level, switch.reviewed)),
                on_trial: members()
                    .flat_map(|rule| trials(rule, named, switches, checked))
                    .collect(),
                named: members()
                    .filter_map(|rule| {
                        named
                            .iter()
                            .find(|(other, _)| other.id == rule.id)
                            .map(|(_, level)| (rule.id, *level))
                    })
                    .collect(),
            }
        })
        .collect()
}

/// An error about the repository file: its path, then the message.
pub(crate) fn config_error(repository_file: &Path, message: &str) -> CheckConfigError {
    CheckConfigError(format!("{}: {message}", repository_file.display()))
}

/// The repository file as a TOML table, or `None` when the file does not exist.
fn read_table(repository_file: &Path) -> Result<Option<toml::Table>, CheckConfigError> {
    let text = match fs::read_to_string(repository_file) {
        Ok(text) => text,
        Err(failure) if failure.kind() == ErrorKind::NotFound => return Ok(None),
        Err(failure) => {
            return Err(config_error(
                repository_file,
                &format!("cannot read the file: {failure}"),
            ));
        }
    };
    text.parse()
        .map(Some)
        .map_err(|failure: toml::de::Error| config_error(repository_file, &failure.to_string()))
}

/// What the `[check]` table says.
struct CheckTable {
    /// The files that `check` skips.
    exclude: ExcludedPaths,
    /// Where the test code is.
    test_paths: TestPaths,
}

/// Read the `[check]` table, or the defaults when there is none: no file is skipped, and the
/// test paths are the default list.
fn check_table(table: Option<&toml::Value>) -> Result<CheckTable, String> {
    let empty = toml::Table::new();
    let table = match table {
        None => &empty,
        Some(value) => value
            .as_table()
            .ok_or_else(|| "`check` must be a table: write `[check]`".to_owned())?,
    };
    if let Some(key) = table.keys().find(|key| !CHECK_KEYS.contains(&key.as_str())) {
        let keys: Vec<String> = CHECK_KEYS.iter().map(|key| format!("`{key}`")).collect();
        return Err(format!(
            "check.{key}: unknown key; the table holds {}",
            word_list(&keys)
        ));
    }
    let exclude = ExcludedPaths::try_from(globs(table, EXCLUDE_KEY)?)?;
    let test_paths = TestPaths::new(
        &globs(table, TEST_PATHS_KEY)?,
        &globs(table, DROP_TEST_PATHS_KEY)?,
    )?;
    Ok(CheckTable {
        exclude,
        test_paths,
    })
}

/// The globs of `key` in the `[check]` table: none when the key is missing.
fn globs(table: &toml::Table, key: &str) -> Result<Vec<String>, String> {
    let Some(value) = table.get(key) else {
        return Ok(Vec::new());
    };
    value
        .as_array()
        .and_then(|globs| {
            globs
                .iter()
                .map(|glob| glob.as_str().map(str::to_owned))
                .collect()
        })
        .ok_or_else(|| format!("check.{key}: must be a list of globs, each one text"))
}

/// The level word that turns a rule off. `off` is not a [`Level`]: a rule that
/// is off never runs, so a finding never has it.
pub const OFF: &str = "off";

/// The quoted words of the levels, for an error message.
fn quoted_levels() -> Vec<String> {
    Level::ALL
        .map(|level| format!("\"{}\"", level.word()))
        .into()
}

/// The permitted level words of a `[rules]` line, for an error message:
/// `"required", "flagged", "report-only" and "off"`.
fn level_words() -> String {
    let mut words = quoted_levels();
    words.push(format!("\"{OFF}\""));
    word_list(&words)
}

/// What one `[rules]` line says: the rule, and the level it runs at, or `None` for `off`.
type RuleLine = (&'static RuleSpec, Option<Level>);

/// The lines of the `[rules]` table, in the order of the registry.
fn named_rules(table: Option<&toml::Value>) -> Result<Vec<RuleLine>, String> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    let Some(table) = table.as_table() else {
        return Err("`rules` must be a table: write `[rules]`".to_owned());
    };
    if let Some(name) = table
        .keys()
        .find(|name| !REGISTRY.iter().any(|rule| rule.id == name.as_str()))
    {
        let known: Vec<&str> = REGISTRY.iter().map(|rule| rule.id).collect();
        return Err(format!(
            "rules.{name}: unknown rule; the rules are {}",
            known.join(", ")
        ));
    }
    let mut named = Vec::new();
    for rule in REGISTRY {
        let Some(value) = table.get(rule.id) else {
            continue;
        };
        let level = match value.as_str() {
            Some(OFF) => None,
            word => Some(word.and_then(Level::from_word).ok_or_else(|| {
                format!(
                    "rules.{}: unknown level {value}; the levels are {}",
                    rule.id,
                    level_words()
                )
            })?),
        };
        named.push((rule, level));
    }
    Ok(named)
}

/// The packs that the `[packs]` table switches on, in the order of [`PACKS`].
fn pack_switches(table: Option<&toml::Value>) -> Result<Vec<PackSwitch>, String> {
    let Some(table) = table else {
        return Ok(Vec::new());
    };
    let Some(table) = table.as_table() else {
        return Err("`packs` must be a table: write `[packs]`".to_owned());
    };
    if let Some(name) = table
        .keys()
        .find(|name| !PACKS.iter().any(|pack| pack.name == name.as_str()))
    {
        let known: Vec<&str> = PACKS.iter().map(|pack| pack.name).collect();
        return Err(format!(
            "packs.{name}: unknown pack; the packs are {}",
            known.join(", ")
        ));
    }
    let mut switches = Vec::new();
    for pack in PACKS {
        if let Some(line) = table.get(pack.name) {
            switches.push(pack_switch(pack, line)?);
        }
    }
    Ok(switches)
}

/// One line of the `[packs]` table. Both keys are required, and no other key is known.
fn pack_switch(pack: &'static PackSpec, line: &toml::Value) -> Result<PackSwitch, String> {
    let name = pack.name;
    let example = format!("{name} = {{ level = \"required\", reviewed = 1 }}");
    let Some(line) = line.as_table() else {
        return Err(format!("packs.{name}: must be a table; write {example}"));
    };
    if let Some(key) = line
        .keys()
        .find(|key| ![PACK_LEVEL_KEY, PACK_REVIEWED_KEY].contains(&key.as_str()))
    {
        return Err(format!(
            "packs.{name}.{key}: unknown key; the line holds `{PACK_LEVEL_KEY}` and `{PACK_REVIEWED_KEY}`"
        ));
    }
    let missing = |key: &str| format!("packs.{name}.{key}: missing; write {example}");
    let level = line
        .get(PACK_LEVEL_KEY)
        .ok_or_else(|| missing(PACK_LEVEL_KEY))?;
    let level = level.as_str().and_then(Level::from_word).ok_or_else(|| {
        format!(
            "packs.{name}.{PACK_LEVEL_KEY}: unknown level {level}; the levels are {}; to switch a pack off, remove the line",
            word_list(&quoted_levels())
        )
    })?;
    let reviewed = line
        .get(PACK_REVIEWED_KEY)
        .ok_or_else(|| missing(PACK_REVIEWED_KEY))?;
    let reviewed = reviewed
        .as_integer()
        .and_then(|number| u32::try_from(number).ok())
        .filter(|number| *number >= 1)
        .ok_or_else(|| {
            format!(
                "packs.{name}.{PACK_REVIEWED_KEY}: must be a whole number of 1 or more, the edition of the pack that you last reviewed; found {reviewed}"
            )
        })?;
    Ok(PackSwitch {
        pack,
        level,
        reviewed,
    })
}

/// How the configuration treats one rule: the level that it runs at, or `None` when it
/// does not run, and whether it runs on trial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Standing {
    level: Option<Level>,
    on_trial: bool,
    /// The edition of the pack that the repository reviewed, when the pack decides.
    reviewed: Option<u32>,
}

/// The standing of `rule` in a repository whose checked files have the languages `checked`.
/// The first line that applies decides (docs/design/packs.md, "The level of one rule"):
///
/// 1. A `[rules]` line names the rule: that level, or `off`. It is never on trial.
/// 2. Its pack is on, and the edition of the rule is later than `reviewed`: `report-only`,
///    on trial. But a rule whose languages are a list, a pattern rule, does not run when no
///    language of it is in `checked` (docs/design/language-rules.md, "The policy").
/// 3. Its pack is on: the lower of the level of the pack and the recommended level of the
///    rule.
/// 4. Otherwise the rule does not run.
fn standing(
    rule: &RuleSpec,
    named: &[RuleLine],
    packs: &[PackSwitch],
    checked: &[Language],
) -> Standing {
    let off = Standing {
        level: None,
        on_trial: false,
        reviewed: None,
    };
    if let Some((_, level)) = named.iter().find(|(other, _)| other.id == rule.id) {
        return Standing {
            level: *level,
            on_trial: false,
            reviewed: None,
        };
    }
    let Some(membership) = rule.membership else {
        return off;
    };
    let Some(switch) = packs
        .iter()
        .find(|switch| switch.pack.name == membership.pack)
    else {
        return off;
    };
    if membership.edition > switch.reviewed {
        if rule
            .languages()
            .is_some_and(|languages| !languages.iter().any(|language| checked.contains(language)))
        {
            return off;
        }
        return Standing {
            level: Some(Level::ReportOnly),
            on_trial: true,
            reviewed: Some(switch.reviewed),
        };
    }
    Standing {
        level: Some(switch.level.lower(membership.recommended)),
        on_trial: false,
        reviewed: Some(switch.reviewed),
    }
}

/// The rule as it runs on checked files of the languages `checked`, or `None` when it does
/// not run.
fn enabled(
    rule: &'static RuleSpec,
    named: &[RuleLine],
    packs: &[PackSwitch],
    checked: &[Language],
) -> Option<EnabledRule> {
    let standing = standing(rule, named, packs, checked);
    standing.level.map(|level| EnabledRule {
        rule,
        level,
        on_trial: standing.on_trial,
        reviewed: standing.reviewed,
    })
}

/// What of `rule` runs on trial on checked files of the languages `checked`: the whole rule,
/// or else each of its languages on trial, in the order of its membership.
fn trials(
    rule: &RuleSpec,
    named: &[RuleLine],
    packs: &[PackSwitch],
    checked: &[Language],
) -> Vec<Trial> {
    let standing = standing(rule, named, packs, checked);
    if standing.on_trial {
        return vec![Trial {
            rule: rule.id,
            language: None,
        }];
    }
    languages_on_trial(rule, standing.reviewed)
        .map(|language| Trial {
            rule: rule.id,
            language: Some(language),
        })
        .collect()
}

/// The notes for stderr about the packs that are on, one line for each pack that needs one,
/// in the order of the packs (docs/design/packs.md, "A rule that arrives later"):
/// a pack with rules on trial, and a pack that `reviewed` is ahead of. The rules of
/// `registry` say the edition of each pack. `checked` holds the languages of the checked files
/// of the run: a rule on trial with none of them is not on trial, so the note leaves it out
/// (docs/design/language-rules.md, "The policy").
fn pack_notes(
    registry: &[RuleSpec],
    named: &[RuleLine],
    packs: &[PackSwitch],
    checked: &[Language],
) -> Vec<String> {
    packs
        .iter()
        .filter_map(|switch| {
            let name = switch.pack.name;
            let edition = switch.pack.edition(registry);
            if switch.reviewed > edition {
                return Some(format!(
                    "proctor: packs.{name}.{PACK_REVIEWED_KEY} is {}, and this proctor's {name} is at edition {edition}",
                    switch.reviewed
                ));
            }
            let on_trial: Vec<String> = registry
                .iter()
                .filter(|rule| {
                    rule.membership
                        .is_some_and(|membership| membership.pack == name)
                })
                .flat_map(|rule| trials(rule, named, packs, checked))
                .map(|trial| match trial.language {
                    None => trial.rule.to_owned(),
                    Some(language) => format!("{} for {}", trial.rule, language.title()),
                })
                .collect();
            if on_trial.is_empty() {
                return None;
            }
            Some(format!(
                "proctor: {name} is at edition {edition} and you reviewed edition {}. On trial, running report-only: {}. See its findings with `proctor check --include-report-only`, then set packs.{name}.{PACK_REVIEWED_KEY} = {edition}",
                switch.reviewed,
                on_trial.join(", ")
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    //! Unit tests of pure functions: the standing of a rule and the pack notes take the
    //! configuration and the registry as arguments, so a test can hand them a registry with
    //! a second edition, which no real pack has yet (docs/design/packs.md, "How we'll know
    //! it works").

    use super::*;
    use crate::rules::{Found, LanguageEdition, Membership, no_swallowed_error};

    static CORE_PACK: PackSpec = PackSpec {
        name: "core",
        purpose: "",
        needs: "",
        found: Found::Fixed(""),
    };
    static OTHER_PACK: PackSpec = PackSpec {
        name: "other",
        purpose: "",
        needs: "",
        found: Found::Fixed(""),
    };

    /// A rule with the slug `id`, in `pack` at `edition`, recommended at `recommended`.
    fn rule_in(
        id: &'static str,
        pack: &'static str,
        edition: u32,
        recommended: Level,
    ) -> &'static RuleSpec {
        Box::leak(Box::new(RuleSpec {
            id,
            membership: Some(Membership {
                pack,
                edition,
                recommended,
                later_languages: &[],
            }),
            ..no_swallowed_error::rule::RULE
        }))
    }

    fn switch(pack: &'static PackSpec, level: Level, reviewed: u32) -> PackSwitch {
        PackSwitch {
            pack,
            level,
            reviewed,
        }
    }

    /// The registry of the tests: `core` has edition 1 with `old` and `old-2`, edition 2
    /// with `new` and edition 3 with `newest`. `other` has only edition 1, with `lone`.
    fn registry() -> Vec<RuleSpec> {
        let copy = |rule: &'static RuleSpec| RuleSpec {
            id: rule.id,
            membership: rule.membership,
            ..no_swallowed_error::rule::RULE
        };
        [
            rule_in("old", "core", 1, Level::Required),
            rule_in("old-2", "core", 1, Level::Flagged),
            rule_in("new", "core", 2, Level::Required),
            rule_in("newest", "core", 3, Level::Flagged),
            rule_in("lone", "other", 1, Level::Flagged),
        ]
        .map(copy)
        .into()
    }

    fn rule<'a>(registry: &'a [RuleSpec], id: &str) -> &'a RuleSpec {
        registry.iter().find(|rule| rule.id == id).unwrap()
    }

    fn standing_of(id: &str, named: &[RuleLine], packs: &[PackSwitch]) -> (Option<Level>, bool) {
        let registry = registry();
        let standing = standing(rule(&registry, id), named, packs, Language::ALL);
        (standing.level, standing.on_trial)
    }

    /// A `[rules]` line for the rule `id` of `registry()`. The registry is leaked so the
    /// line can hold a `'static` rule, as the line of a real `[rules]` table does.
    fn named(id: &str, level: Option<Level>) -> RuleLine {
        let registry: &'static [RuleSpec] = Box::leak(registry().into_boxed_slice());
        (rule(registry, id), level)
    }

    #[test]
    fn a_rule_later_than_reviewed_runs_report_only_on_trial_whatever_the_ceiling() {
        for ceiling in [Level::Required, Level::Flagged, Level::ReportOnly] {
            let packs = [switch(&CORE_PACK, ceiling, 1)];
            assert_eq!(
                standing_of("new", &[], &packs),
                (Some(Level::ReportOnly), true),
                "{ceiling:?}"
            );
        }
    }

    #[test]
    fn every_edition_after_reviewed_is_on_trial_and_none_before_or_at_it() {
        let packs = [switch(&CORE_PACK, Level::Required, 2)];

        assert_eq!(
            standing_of("old", &[], &packs),
            (Some(Level::Required), false)
        );
        assert_eq!(
            standing_of("new", &[], &packs),
            (Some(Level::Required), false)
        );
        assert_eq!(
            standing_of("newest", &[], &packs),
            (Some(Level::ReportOnly), true)
        );
    }

    #[test]
    fn a_rule_at_or_before_reviewed_runs_at_the_lower_of_the_ceiling_and_its_recommended_level() {
        let required = [switch(&CORE_PACK, Level::Required, 3)];
        let flagged = [switch(&CORE_PACK, Level::Flagged, 3)];

        assert_eq!(standing_of("old", &[], &required).0, Some(Level::Required));
        assert_eq!(standing_of("old-2", &[], &required).0, Some(Level::Flagged));
        assert_eq!(standing_of("old", &[], &flagged).0, Some(Level::Flagged));
    }

    #[test]
    fn a_rules_line_beats_the_trial_and_the_rule_is_then_not_on_trial() {
        let packs = [switch(&CORE_PACK, Level::Required, 1)];

        for level in [Level::Required, Level::Flagged, Level::ReportOnly] {
            assert_eq!(
                standing_of("new", &[named("new", Some(level))], &packs),
                (Some(level), false)
            );
        }
        assert_eq!(
            standing_of("new", &[named("new", None)], &packs),
            (None, false)
        );
    }

    #[test]
    fn a_rule_of_a_pack_that_is_not_on_does_not_run_and_is_not_on_trial() {
        let packs = [switch(&OTHER_PACK, Level::Required, 1)];

        assert_eq!(standing_of("new", &[], &packs), (None, false));
        assert_eq!(standing_of("new", &[], &[]), (None, false));
    }

    #[test]
    fn the_trial_note_names_both_editions_the_rule_and_the_command_that_shows_its_findings() {
        let packs = [switch(&CORE_PACK, Level::Required, 1)];
        let registry: Vec<RuleSpec> = registry()
            .into_iter()
            .filter(|rule| rule.id != "newest")
            .collect();

        assert_eq!(
            pack_notes(&registry, &[], &packs, Language::ALL),
            [
                "proctor: core is at edition 2 and you reviewed edition 1. On trial, running report-only: new. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 2"
            ]
        );
    }

    #[test]
    fn the_trial_note_lists_every_rule_on_trial_in_the_order_of_the_registry() {
        let packs = [switch(&CORE_PACK, Level::Flagged, 1)];

        assert_eq!(
            pack_notes(&registry(), &[], &packs, Language::ALL),
            [
                "proctor: core is at edition 3 and you reviewed edition 1. On trial, running report-only: new, newest. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 3"
            ]
        );
    }

    #[test]
    fn the_trial_note_stops_listing_a_rule_that_a_rules_line_names() {
        let packs = [switch(&CORE_PACK, Level::Flagged, 1)];

        let notes = pack_notes(
            &registry(),
            &[named("new", Some(Level::Flagged))],
            &packs,
            Language::ALL,
        );
        assert_eq!(notes.len(), 1);
        assert!(
            notes[0].contains("report-only: newest. See its"),
            "{}",
            notes[0]
        );

        let both = [named("new", None), named("newest", Some(Level::ReportOnly))];
        assert_eq!(
            pack_notes(&registry(), &both, &packs, Language::ALL),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_pack_with_no_rule_on_trial_gets_no_trial_note() {
        let packs = [switch(&CORE_PACK, Level::Required, 3)];

        assert_eq!(
            pack_notes(&registry(), &[], &packs, Language::ALL),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_pack_that_is_not_on_gets_no_note_whatever_its_editions() {
        assert_eq!(
            pack_notes(&registry(), &[], &[], Language::ALL),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_reviewed_ahead_of_the_edition_of_this_proctor_gets_a_note_with_both_numbers() {
        let packs = [switch(&CORE_PACK, Level::Required, 5)];

        assert_eq!(
            pack_notes(&registry(), &[], &packs, Language::ALL),
            ["proctor: packs.core.reviewed is 5, and this proctor's core is at edition 3"]
        );
    }

    #[test]
    fn a_reviewed_equal_to_the_edition_gets_no_note() {
        let packs = [switch(&CORE_PACK, Level::Required, 3)];

        assert_eq!(
            pack_notes(&registry(), &[], &packs, Language::ALL),
            Vec::<String>::new()
        );
    }

    #[test]
    fn each_pack_that_needs_a_note_gets_one_line_in_the_order_of_the_packs() {
        let packs = [
            switch(&CORE_PACK, Level::Required, 1),
            switch(&OTHER_PACK, Level::Required, 4),
        ];

        let notes = pack_notes(&registry(), &[], &packs, Language::ALL);

        assert_eq!(notes.len(), 2, "{notes:?}");
        assert!(notes[0].starts_with("proctor: core is at edition 3 and you reviewed edition 1."));
        assert_eq!(
            notes[1],
            "proctor: packs.other.reviewed is 4, and this proctor's other is at edition 1"
        );
    }

    /// Both test packs, as `PACKS` holds the real ones.
    fn all_packs() -> &'static [PackSpec] {
        Box::leak(Box::new([
            PackSpec {
                name: "core",
                purpose: "",
                needs: "",
                found: Found::Fixed(""),
            },
            PackSpec {
                name: "other",
                purpose: "",
                needs: "",
                found: Found::Fixed(""),
            },
        ]))
    }

    #[test]
    fn a_standing_has_one_entry_for_each_pack_in_order_with_its_edition_and_its_line() {
        let packs = all_packs();
        let switches = [PackSwitch {
            pack: &packs[1],
            level: Level::Flagged,
            reviewed: 9,
        }];

        let standings = standings(packs, &registry(), &[], &switches, Language::ALL);

        let names: Vec<&str> = standings.iter().map(|s| s.pack.name).collect();
        let editions: Vec<u32> = standings.iter().map(|s| s.edition).collect();
        let lines: Vec<Option<(Level, u32)>> = standings.iter().map(|s| s.switch).collect();
        assert_eq!(names, ["core", "other"]);
        assert_eq!(editions, [3, 1]);
        assert_eq!(lines, [None, Some((Level::Flagged, 9))]);
    }

    #[test]
    fn a_standing_lists_the_rules_on_trial_of_its_own_pack_in_registry_order() {
        let packs = all_packs();
        let switches = [
            PackSwitch {
                pack: &packs[0],
                level: Level::Required,
                reviewed: 1,
            },
            PackSwitch {
                pack: &packs[1],
                level: Level::Required,
                reviewed: 1,
            },
        ];

        let standings = standings(packs, &registry(), &[], &switches, Language::ALL);

        assert_eq!(standings[0].on_trial, whole(&["new", "newest"]));
        assert_eq!(standings[1].on_trial, Vec::<Trial>::new());
    }

    #[test]
    fn a_rule_that_a_rules_line_names_is_listed_as_named_and_no_longer_on_trial() {
        let packs = all_packs();
        let switches = [PackSwitch {
            pack: &packs[0],
            level: Level::Required,
            reviewed: 1,
        }];
        let named = [
            named("newest", None),
            named("new", Some(Level::Flagged)),
            named("lone", Some(Level::Required)),
        ];

        let standings = standings(packs, &registry(), &named, &switches, Language::ALL);

        assert_eq!(standings[0].on_trial, Vec::<Trial>::new());
        assert_eq!(
            standings[0].named,
            [("new", Some(Level::Flagged)), ("newest", None)]
        );
        assert_eq!(standings[1].named, [("lone", Some(Level::Required))]);
    }

    #[test]
    fn a_pack_that_is_off_still_lists_its_named_rules_and_has_none_on_trial() {
        let packs = all_packs();
        let named = [named("old", Some(Level::Required))];

        let standings = standings(packs, &registry(), &named, &[], Language::ALL);

        assert_eq!(standings[0].switch, None);
        assert_eq!(standings[0].on_trial, Vec::<Trial>::new());
        assert_eq!(standings[0].named, [("old", Some(Level::Required))]);
    }

    /// Each slug as a whole rule on trial.
    fn whole(slugs: &[&'static str]) -> Vec<Trial> {
        slugs
            .iter()
            .map(|&rule| Trial {
                rule,
                language: None,
            })
            .collect()
    }

    static LAYERS_PACK: PackSpec = PackSpec {
        name: "layers",
        purpose: "",
        needs: "",
        found: Found::Fixed(""),
    };

    /// Java joins a rule at edition 4 of `layers`.
    static JAVA_AT_4: &[LanguageEdition] = &[LanguageEdition {
        language: Language::Java,
        edition: 4,
    }];

    /// The registry of the language tests, as docs/design/java-imports.md, "The trial" has it:
    /// `layers` has L1 at edition 1, L2 at 2 and L3 at 3, and Java joins L1 and L2 at edition
    /// 4, which holds no new rule. It is leaked, so a `[rules]` line can hold a rule of it.
    fn java_registry() -> &'static [RuleSpec] {
        let rule = |id, edition, later_languages| RuleSpec {
            id,
            membership: Some(Membership {
                pack: "layers",
                edition,
                recommended: Level::Required,
                later_languages,
            }),
            ..no_swallowed_error::rule::RULE
        };
        Box::leak(Box::new([
            rule("no-undeclared-layer-import", 1, JAVA_AT_4),
            rule("no-layer-cycle", 2, JAVA_AT_4),
            rule("no-banned-package-import", 3, &[]),
        ]))
    }

    const L1: &str = "no-undeclared-layer-import";

    /// The rule `id` of `java_registry()` as it runs under `named` and `packs`.
    fn enabled_in_java_registry(
        id: &str,
        named: &[RuleLine],
        packs: &[PackSwitch],
    ) -> Option<EnabledRule> {
        enabled(rule(java_registry(), id), named, packs, Language::ALL)
    }

    #[test]
    fn below_the_edition_of_its_language_a_finding_is_report_only_and_other_languages_keep_the_level()
     {
        let packs = [switch(&LAYERS_PACK, Level::Required, 3)];

        let l1 = enabled_in_java_registry(L1, &[], &packs).expect("the pack turns L1 on");

        assert_eq!(l1.level_in(Language::Java), Level::ReportOnly);
        assert_eq!(l1.level_in(Language::TypeScript), Level::Required);
        assert_eq!(l1.level_in(Language::Rust), Level::Required);
        assert!(!l1.on_trial);
    }

    #[test]
    fn at_or_after_the_edition_of_its_language_a_finding_has_the_level_of_the_rule() {
        for (ceiling, reviewed) in [
            (Level::Required, 4),
            (Level::Flagged, 4),
            (Level::Required, 5),
        ] {
            let packs = [switch(&LAYERS_PACK, ceiling, reviewed)];

            let l1 = enabled_in_java_registry(L1, &[], &packs).expect("the pack turns L1 on");

            assert_eq!(l1.level_in(Language::Java), ceiling, "reviewed {reviewed}");
        }
    }

    #[test]
    fn a_rules_line_gives_its_own_level_to_a_language_on_trial() {
        let packs = [switch(&LAYERS_PACK, Level::Required, 3)];
        let line = |level| [(rule(java_registry(), L1), Some(level))];

        for level in [Level::Required, Level::Flagged, Level::ReportOnly] {
            let l1 =
                enabled_in_java_registry(L1, &line(level), &packs).expect("the line turns L1 on");
            assert_eq!(l1.level_in(Language::Java), level);
        }
        // No pack is on: the line alone turns the rule on, with no trial.
        let l1 = enabled_in_java_registry(L1, &line(Level::Required), &[])
            .expect("the line turns L1 on");
        assert_eq!(l1.level_in(Language::Java), Level::Required);
    }

    #[test]
    fn a_rule_on_trial_is_report_only_in_every_language() {
        let packs = [switch(&LAYERS_PACK, Level::Required, 1)];

        let l2 =
            enabled_in_java_registry("no-layer-cycle", &[], &packs).expect("the pack turns L2 on");

        assert_eq!(l2.level_in(Language::Java), Level::ReportOnly);
        assert_eq!(l2.level_in(Language::TypeScript), Level::ReportOnly);
    }

    #[test]
    fn the_edition_of_a_pack_counts_the_edition_at_which_a_language_joined() {
        assert_eq!(LAYERS_PACK.edition(java_registry()), 4);
    }

    #[test]
    fn the_trial_note_names_the_language_of_each_rule_whose_language_is_on_trial() {
        let packs = [switch(&LAYERS_PACK, Level::Required, 3)];

        assert_eq!(
            pack_notes(java_registry(), &[], &packs, Language::ALL),
            [
                "proctor: layers is at edition 4 and you reviewed edition 3. On trial, running report-only: no-undeclared-layer-import for Java, no-layer-cycle for Java. See its findings with `proctor check --include-report-only`, then set packs.layers.reviewed = 4"
            ]
        );
    }

    #[test]
    fn the_trial_note_names_a_whole_rule_on_trial_without_its_languages() {
        let packs = [switch(&LAYERS_PACK, Level::Required, 1)];

        assert_eq!(
            pack_notes(java_registry(), &[], &packs, Language::ALL),
            [
                "proctor: layers is at edition 4 and you reviewed edition 1. On trial, running report-only: no-undeclared-layer-import for Java, no-layer-cycle, no-banned-package-import. See its findings with `proctor check --include-report-only`, then set packs.layers.reviewed = 4"
            ]
        );
    }

    #[test]
    fn the_trial_note_leaves_out_the_language_of_a_rule_that_a_rules_line_names() {
        let packs = [switch(&LAYERS_PACK, Level::Required, 3)];
        let named = [(rule(java_registry(), L1), Some(Level::Flagged))];

        assert_eq!(
            pack_notes(java_registry(), &named, &packs, Language::ALL),
            [
                "proctor: layers is at edition 4 and you reviewed edition 3. On trial, running report-only: no-layer-cycle for Java. See its findings with `proctor check --include-report-only`, then set packs.layers.reviewed = 4"
            ]
        );
    }

    #[test]
    fn no_trial_note_once_the_edition_of_the_language_is_reviewed() {
        let packs = [switch(&LAYERS_PACK, Level::Required, 4)];

        assert_eq!(
            pack_notes(java_registry(), &[], &packs, Language::ALL),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_standing_lists_each_language_on_trial_beside_its_rule() {
        let all_packs: &'static [PackSpec] = Box::leak(Box::new([PackSpec {
            name: "layers",
            purpose: "",
            needs: "",
            found: Found::Fixed(""),
        }]));
        let switches = [switch(&all_packs[0], Level::Required, 3)];

        let standings = standings(all_packs, java_registry(), &[], &switches, Language::ALL);

        assert_eq!(
            standings[0].on_trial,
            [
                Trial {
                    rule: L1,
                    language: Some(Language::Java)
                },
                Trial {
                    rule: "no-layer-cycle",
                    language: Some(Language::Java)
                },
            ]
        );
    }

    /// The registry of the tests of the trial filter by language (docs/design/language-rules.md,
    /// "The policy"): `core` has `old` at edition 1, a pattern rule with a pattern in every
    /// language, then `csharp` at edition 2, a pattern rule with a C# pattern only, and
    /// `boundary` at edition 3, a boundary rule. It is leaked, so a `[rules]` line can hold a
    /// rule of it.
    fn language_registry() -> &'static [RuleSpec] {
        static CSHARP_ONLY: &[crate::pattern::LanguagePattern] =
            &[crate::pattern::LanguagePattern {
                language: Language::CSharp,
                yaml: "",
                offending_code: crate::pattern::OffendingCode::Matched,
                shared_utils: None,
            }];
        let membership = |edition| {
            Some(Membership {
                pack: "core",
                edition,
                recommended: Level::Required,
                later_languages: &[],
            })
        };
        Box::leak(Box::new([
            RuleSpec {
                id: "old",
                membership: membership(1),
                ..no_swallowed_error::rule::RULE
            },
            RuleSpec {
                id: "csharp",
                membership: membership(2),
                kind: crate::rules::RuleKind::Pattern(CSHARP_ONLY),
                ..no_swallowed_error::rule::RULE
            },
            RuleSpec {
                id: "boundary",
                membership: membership(3),
                ..crate::rules::no_layer_cycle::rule::RULE
            },
        ]))
    }

    /// The trial note of `core`, edition 3, reviewed at edition 1, that lists `on_trial`.
    fn core_note(on_trial: &str) -> String {
        format!(
            "proctor: core is at edition 3 and you reviewed edition 1. On trial, running report-only: {on_trial}. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 3"
        )
    }

    #[test]
    fn a_rule_on_trial_with_no_checked_file_in_its_languages_is_not_in_the_note() {
        let packs = [switch(&CORE_PACK, Level::Required, 1)];

        assert_eq!(
            pack_notes(language_registry(), &[], &packs, &[Language::Rust]),
            [core_note("boundary")]
        );
        assert_eq!(
            pack_notes(language_registry(), &[], &packs, &[]),
            [core_note("boundary")]
        );
    }

    #[test]
    fn a_checked_file_in_one_language_of_the_rule_puts_it_in_the_note() {
        let packs = [switch(&CORE_PACK, Level::Required, 1)];

        assert_eq!(
            pack_notes(
                language_registry(),
                &[],
                &packs,
                &[Language::Rust, Language::CSharp]
            ),
            [core_note("csharp, boundary")]
        );
    }

    #[test]
    fn a_rule_on_trial_with_no_checked_file_in_its_languages_does_not_run() {
        let packs = [switch(&CORE_PACK, Level::Required, 1)];
        let csharp = rule(language_registry(), "csharp");

        assert!(enabled(csharp, &[], &packs, &[Language::Rust, Language::Java]).is_none());
        let running = enabled(csharp, &[], &packs, &[Language::CSharp]).expect("it runs");
        assert_eq!(running.level, Level::ReportOnly);
        assert!(running.on_trial);
    }

    #[test]
    fn a_rule_past_reviewed_runs_at_its_level_with_no_checked_file_in_its_languages() {
        // `reviewed` passed the edition of the rule while the repository had no C# file, so the
        // first C# file meets the rule at its level, as every older rule meets a new language.
        let packs = [switch(&CORE_PACK, Level::Required, 2)];
        let csharp = rule(language_registry(), "csharp");

        let running = enabled(csharp, &[], &packs, &[]).expect("the pack turns it on");

        assert_eq!(running.level, Level::Required);
        assert!(!running.on_trial);
        assert_eq!(
            pack_notes(language_registry(), &[], &packs, &[]),
            [
                "proctor: core is at edition 3 and you reviewed edition 2. On trial, running report-only: boundary. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 3"
            ]
        );
    }

    #[test]
    fn a_rules_line_runs_a_rule_with_no_checked_file_in_its_languages() {
        let csharp = rule(language_registry(), "csharp");
        let named = [(csharp, Some(Level::Flagged))];

        let running = enabled(csharp, &named, &[], &[]).expect("the line turns it on");

        assert_eq!(running.level, Level::Flagged);
    }

    #[test]
    fn a_boundary_rule_on_trial_is_listed_whatever_the_checked_files() {
        // The languages of a boundary rule are not a list in the registry, so nothing filters it.
        let packs = [switch(&CORE_PACK, Level::Required, 2)];
        let boundary = rule(language_registry(), "boundary");

        assert!(enabled(boundary, &[], &packs, &[]).is_some_and(|rule| rule.on_trial));
    }

    #[test]
    fn a_standing_leaves_out_a_rule_on_trial_with_no_checked_file_in_its_languages() {
        let packs = all_packs();
        let switches = [switch(&packs[0], Level::Required, 1)];

        let rust_only = standings(
            packs,
            language_registry(),
            &[],
            &switches,
            &[Language::Rust],
        );
        let with_csharp = standings(
            packs,
            language_registry(),
            &[],
            &switches,
            &[Language::CSharp],
        );

        assert_eq!(rust_only[0].on_trial, whole(&["boundary"]));
        assert_eq!(with_csharp[0].on_trial, whole(&["csharp", "boundary"]));
    }
}

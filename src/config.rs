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
use crate::paths::ExcludedPaths;
use crate::rules::{REGISTRY, RuleSpec};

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
const CHECK_KEY: &str = "check";

/// The key of the `[check]` table that lists the files that `check` skips.
const EXCLUDE_KEY: &str = "exclude";

/// The top-level keys of the repository file besides `gate`, which this reader
/// does not own.
const REPOSITORY_KEYS: &[&str] = &[RULES_KEY, CHECK_KEY];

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
        let tables = other_keys
            .iter()
            .map(|name| format!("`[{name}]`"))
            .collect::<Vec<_>>();
        format!("`[[gate]]` tables and the {} tables", tables.join(" and "))
    };
    format!("unknown top-level key `{key}`; the file holds {holds}")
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

/// A rule that the repository turned on, and the level it chose.
#[derive(Debug, Clone, Copy)]
pub struct EnabledRule {
    pub rule: &'static RuleSpec,
    pub level: Level,
}

/// What the repository file says to `proctor check`.
#[derive(Debug)]
pub struct CheckConfig {
    /// The rules that are on, in the order of the registry.
    pub rules: Vec<EnabledRule>,
    /// The files that `check` skips.
    pub exclude: ExcludedPaths,
}

/// A repository file whose `[rules]` or `[check]` table proctor cannot use.
/// The message names the file, and the key when one is at fault.
#[derive(Debug, PartialEq, Eq)]
pub struct CheckConfigError(String);

impl fmt::Display for CheckConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CheckConfigError {}

/// Read the `[rules]` and `[check]` tables of the repository file. A rule that
/// the file does not name, or names as `off`, is not in the result. A missing
/// file turns nothing on. Every name and level is checked, so a typo never
/// switches a rule off.
///
/// # Errors
///
/// A [`CheckConfigError`] when the file cannot be read or is not TOML, when it
/// holds a top-level key besides `gate`, `rules` and `check`, when `rules` is
/// not a table, when a key of `rules` is not a rule, when a level is not
/// `required`, `flagged` or `off`, or when `check` holds a key or a value that
/// proctor does not know.
pub fn check_config(repository_file: &Path) -> Result<CheckConfig, CheckConfigError> {
    let error =
        |message: String| CheckConfigError(format!("{}: {message}", repository_file.display()));
    let text = match fs::read_to_string(repository_file) {
        Ok(text) => text,
        Err(failure) if failure.kind() == ErrorKind::NotFound => {
            return Ok(CheckConfig {
                rules: Vec::new(),
                exclude: ExcludedPaths::none(),
            });
        }
        Err(failure) => return Err(error(format!("cannot read the file: {failure}"))),
    };
    let table: toml::Table = text
        .parse()
        .map_err(|failure: toml::de::Error| error(failure.to_string()))?;
    if let Some(key) = unknown_top_level_key(&table, REPOSITORY_KEYS) {
        return Err(error(unknown_key_message(key, REPOSITORY_KEYS)));
    }

    let exclude = excluded_paths(table.get(CHECK_KEY)).map_err(error)?;
    let rules = enabled_rules(table.get(RULES_KEY)).map_err(error)?;
    Ok(CheckConfig { rules, exclude })
}

/// The files that the `[check]` table says to skip.
fn excluded_paths(table: Option<&toml::Value>) -> Result<ExcludedPaths, String> {
    let Some(table) = table else {
        return Ok(ExcludedPaths::none());
    };
    let Some(table) = table.as_table() else {
        return Err("`check` must be a table: write `[check]`".to_owned());
    };
    if let Some(key) = table.keys().find(|key| key.as_str() != EXCLUDE_KEY) {
        return Err(format!(
            "check.{key}: unknown key; the table holds `{EXCLUDE_KEY}`"
        ));
    }
    let Some(exclude) = table.get(EXCLUDE_KEY) else {
        return Ok(ExcludedPaths::none());
    };
    let globs: Option<Vec<String>> = exclude.as_array().and_then(|globs| {
        globs
            .iter()
            .map(|glob| glob.as_str().map(str::to_owned))
            .collect()
    });
    let Some(globs) = globs else {
        return Err(format!(
            "check.{EXCLUDE_KEY}: must be a list of globs, each one text"
        ));
    };
    ExcludedPaths::try_from(globs)
}

/// The level word that turns a rule off. `off` is not a [`Level`]: a rule that
/// is off never runs, so a finding never has it.
const OFF: &str = "off";

/// The permitted level words for an error message: `"required", "flagged" and "off"`.
fn level_words() -> String {
    let levels = Level::ALL
        .map(|level| format!("\"{}\"", level.word()))
        .join(", ");
    format!("{levels} and \"{OFF}\"")
}

/// The rules that the `[rules]` table turns on.
fn enabled_rules(table: Option<&toml::Value>) -> Result<Vec<EnabledRule>, String> {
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
    let mut enabled = Vec::new();
    for rule in REGISTRY {
        let Some(value) = table.get(rule.id) else {
            continue;
        };
        let level = match value.as_str() {
            Some(OFF) => continue,
            Some(word) => Level::from_word(word),
            None => None,
        };
        let Some(level) = level else {
            return Err(format!(
                "rules.{}: unknown level {value}; the levels are {}",
                rule.id,
                level_words()
            ));
        };
        enabled.push(EnabledRule { rule, level });
    }
    Ok(enabled)
}

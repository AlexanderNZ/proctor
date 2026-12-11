//! The findings log: report-only findings, appended as `jsonl` lines to
//! `<state>/proctor/findings/<repository hash>/<date>.jsonl`
//! (docs/design/check-engine.md, "Report-only, and why it exists").

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::hash::sha256_hex;

/// The log could not be written. The message names the folder or file.
#[derive(Debug, PartialEq, Eq)]
pub struct LogError(String);

impl fmt::Display for LogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LogError {}

/// Append `lines`, which end with a newline, to the log of the repository at
/// `top_level` for the UTC day of `now`. Folders and the file are made when
/// they are missing. The log folder is named from the resolved path of
/// `top_level`, so two spellings of one repository (a symbolic link) share
/// one log.
///
/// # Errors
///
/// A [`LogError`] when no state folder can be named, when `now` is before 1970,
/// when `top_level` cannot be resolved, or when the folder or the file cannot
/// be written.
pub fn append(
    state_dir: Option<&Path>,
    top_level: &Path,
    lines: &str,
    now: SystemTime,
) -> Result<(), LogError> {
    let Some(state_dir) = state_dir else {
        return Err(LogError(
            "cannot write the findings log: no state folder can be named; set XDG_STATE_HOME or HOME"
                .to_owned(),
        ));
    };
    let since_epoch = now.duration_since(SystemTime::UNIX_EPOCH).map_err(|_| {
        LogError("cannot name the log of today: the clock is before 1970".to_owned())
    })?;
    let resolved = fs::canonicalize(top_level).map_err(|error| {
        LogError(format!(
            "cannot name the findings log of {}: the folder cannot be resolved: {error}",
            top_level.display()
        ))
    })?;
    let directory = folder(state_dir, &resolved);
    let file = directory.join(format!("{}.jsonl", date(since_epoch)));
    let fail = |path: &Path, error: &dyn fmt::Display| {
        LogError(format!(
            "cannot write the findings log {}: {error}",
            path.display()
        ))
    };
    fs::create_dir_all(&directory).map_err(|error| fail(&directory, &error))?;
    // The file is opened for append, so each write goes to the end of the file. A
    // large write can still be split, so the lines of two runs at once can mix.
    OpenOptions::new()
        .append(true)
        .create(true)
        .open(&file)
        .and_then(|mut log| log.write_all(lines.as_bytes()))
        .map_err(|error| fail(&file, &error))
}

/// `<state>/proctor/findings/<SHA-256 of the top level path>`.
fn folder(state_dir: &Path, top_level: &Path) -> PathBuf {
    state_dir
        .join("proctor")
        .join("findings")
        .join(sha256_hex(&[top_level.to_string_lossy().as_bytes()]))
}

/// The UTC date, `YYYY-MM-DD`, of a moment `since_epoch` after 1970-01-01.
fn date(since_epoch: Duration) -> String {
    const SECONDS_PER_DAY: u64 = 24 * 60 * 60;
    // The civil date of a day number, by the `civil_from_days` algorithm.
    let shifted = since_epoch.as_secs() / SECONDS_PER_DAY + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: the built binary reads the clock, so it cannot reach a chosen day.

    use super::*;

    const DAY: u64 = 24 * 60 * 60;

    /// The date of the last second of day number `days` after 1970-01-01.
    fn at_end_of_day(days: u64) -> String {
        date(Duration::from_secs(days * DAY + DAY - 1))
    }

    // Each day number is from `date -u -d @<seconds> +%F` of GNU date.
    #[test]
    fn the_date_of_a_moment_is_its_utc_day() {
        assert_eq!(at_end_of_day(0), "1970-01-01");
        assert_eq!(at_end_of_day(11_016), "2000-02-29");
        assert_eq!(at_end_of_day(11_017), "2000-03-01");
        assert_eq!(at_end_of_day(20_798), "2026-12-11");
        // 2100 is not a leap year.
        assert_eq!(at_end_of_day(47_540), "2100-02-28");
        assert_eq!(at_end_of_day(47_541), "2100-03-01");
    }

    const NOW: SystemTime = SystemTime::UNIX_EPOCH;

    /// The one log file under `state`, as lines. The test fails when there is not exactly one.
    fn only_log(state: &Path) -> Vec<String> {
        let findings = state.join("proctor").join("findings");
        let folders: Vec<_> = fs::read_dir(&findings)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(
            folders.len(),
            1,
            "one folder for one repository: {folders:?}"
        );
        let files: Vec<_> = fs::read_dir(&folders[0])
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(files.len(), 1, "one file for one day: {files:?}");
        fs::read_to_string(&files[0])
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    // The built binary cannot reach this: the operating system gives it the resolved
    // current folder, so a unit test passes the two spellings of the top level.
    #[cfg(unix)]
    #[test]
    fn a_symlinked_spelling_of_the_top_level_writes_to_the_same_log_folder() {
        use assert_fs::TempDir;
        let scratch = TempDir::new().unwrap();
        let repository = scratch.path().join("repository");
        fs::create_dir(&repository).unwrap();
        let link = scratch.path().join("link");
        std::os::unix::fs::symlink(&repository, &link).unwrap();
        let state = TempDir::new().unwrap();

        append(Some(state.path()), &repository, "first\n", NOW).unwrap();
        append(Some(state.path()), &link, "second\n", NOW).unwrap();

        assert_eq!(only_log(state.path()), ["first", "second"]);
    }

    #[test]
    fn a_top_level_that_cannot_be_resolved_is_an_error_that_names_it_and_writes_nothing() {
        use assert_fs::TempDir;
        let scratch = TempDir::new().unwrap();
        let missing = scratch.path().join("no-such-repository");
        let state = TempDir::new().unwrap();

        let error = append(Some(state.path()), &missing, "line\n", NOW).unwrap_err();

        assert!(error.to_string().contains("no-such-repository"), "{error}");
        assert!(!state.path().join("proctor").exists());
    }

    #[test]
    fn the_day_changes_at_midnight_utc() {
        let before = Duration::from_secs(20_798 * DAY - 1);
        let after = Duration::from_secs(20_798 * DAY);
        assert_eq!(date(before), "2026-12-10");
        assert_eq!(date(after), "2026-12-11");
    }
}

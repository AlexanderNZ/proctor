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
/// they are missing.
///
/// # Errors
///
/// A [`LogError`] when no state folder can be named, when `now` is before 1970,
/// or when the folder or the file cannot be written.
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
    let directory = folder(state_dir, top_level);
    let file = directory.join(format!("{}.jsonl", date(since_epoch)));
    let fail = |path: &Path, error: &dyn fmt::Display| {
        LogError(format!(
            "cannot write the findings log {}: {error}",
            path.display()
        ))
    };
    fs::create_dir_all(&directory).map_err(|error| fail(&directory, &error))?;
    // One write call, so the lines of two runs at once do not mix.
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
    // The civil date of a day number, by Howard Hinnant's `civil_from_days`.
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

    #[test]
    fn the_day_changes_at_midnight_utc() {
        let before = Duration::from_secs(20_798 * DAY - 1);
        let after = Duration::from_secs(20_798 * DAY);
        assert_eq!(date(before), "2026-12-10");
        assert_eq!(date(after), "2026-12-11");
    }
}

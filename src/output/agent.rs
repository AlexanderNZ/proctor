//! The `agent` format: short, direct text for a coding agent inside a hook
//! (docs/design/check-engine.md, "One finding, four readers"). Every word lands
//! in the agent's limited context, so a finding has a cap and so has a run.

use crate::finding::{Finding, Level};

/// The most characters of one finding.
const FINDING_LIMIT: usize = 700;
/// The most characters of one run, with the note about the findings left out.
const RUN_LIMIT: usize = 4000;
/// What replaces the end of a line that is cut short.
const CUT: char = '…';

/// The findings in the order given, each as a block, with a blank line between
/// blocks:
///
/// ```text
/// R1 no-swallowed-error (required) at src/lib.rs:2:5
/// fact: the error is dropped, not handled
/// code: if let Err(_) = r {}
/// fix: handle the error, or pass it to the caller so the caller sees it
/// ```
///
/// A finding has at most [`FINDING_LIMIT`] characters, and the whole text has
/// at most [`RUN_LIMIT`]. When not every finding fits, the text ends with how
/// many were left out. A report-only finding and an allowed finding have no
/// block: report-only mode is silent to the agent, and an allowed finding is
/// no problem to fix.
pub(super) fn agent(findings: &[Finding<'_>]) -> String {
    let blocks: Vec<String> = findings
        .iter()
        .filter(|finding| !finding.is_allowed() && finding.level != Level::ReportOnly)
        .map(block)
        .collect();
    if blocks.is_empty() {
        return String::new();
    }
    let shown = how_many_fit(&blocks);
    let mut text = blocks[..shown].join("\n");
    if shown < blocks.len() {
        // A blank line, then the note.
        text.push('\n');
        text.push_str(&left_out(blocks.len() - shown));
    }
    text
}

/// A block holds at most [`FINDING_LIMIT`] characters, and the note about the
/// findings left out is short, so one block always fits in a run.
const _: () = assert!(FINDING_LIMIT + 200 < RUN_LIMIT);

/// How many of the first `blocks` fit in [`RUN_LIMIT`] characters, with the
/// note about the rest when they are not all shown. At least one, because one
/// block always fits. `blocks` is not empty.
fn how_many_fit(blocks: &[String]) -> usize {
    let lengths: Vec<usize> = blocks.iter().map(|block| block.chars().count()).collect();
    // The characters of the first `shown` blocks, with a blank line (one character) between them.
    let mut used = lengths.iter().sum::<usize>() + blocks.len() - 1;
    for shown in (1..=blocks.len()).rev() {
        let note = if shown < blocks.len() {
            // A blank line, then the note.
            1 + left_out(blocks.len() - shown).chars().count()
        } else {
            0
        };
        if used + note <= RUN_LIMIT {
            return shown;
        }
        used = used.saturating_sub(lengths[shown - 1] + 1);
    }
    1
}

/// The note that ends a run that left findings out.
fn left_out(count: usize) -> String {
    let findings = if count == 1 { "finding" } else { "findings" };
    format!(
        "{count} more {findings} not shown: fix the ones above, then run `proctor check` again\n"
    )
}

/// One finding: the rule, the place, the fact, the offending line and the fix.
/// The offending line gives way first when the finding is over its cap.
fn block(finding: &Finding<'_>) -> String {
    let words = &finding.rule.agent;
    let head = format!(
        "{} {} ({}) at {}:{}:{}\n",
        finding.rule.code,
        finding.rule.id,
        finding.level.word(),
        finding.path,
        finding.line,
        finding.column
    );
    let fact = format!("fact: {}\n", words.message);
    let fix = format!("fix: {}\n", words.fix);
    let fixed = head.chars().count() + fact.chars().count() + fix.chars().count();
    let room = FINDING_LIMIT.saturating_sub(fixed + "code: \n".len());
    let code = cut(finding.line_text.trim(), room);
    let text = format!("{head}{fact}code: {code}\n{fix}");
    // A path can be long enough that even the fixed words do not fit.
    cut_text(&text, FINDING_LIMIT)
}

/// `text` as it is when it has at most `max` characters, and otherwise its
/// first `max - 1` characters and [`CUT`]. (For a `max` of 0 the result is
/// [`CUT`] alone, and the caller cuts the whole block.)
fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let kept: String = text.chars().take(max.saturating_sub(1)).collect();
    kept + &CUT.to_string()
}

/// A block of lines cut to `max` characters: the end of a block that is too
/// long is cut, and the block keeps its final line break.
fn cut_text(block: &str, max: usize) -> String {
    if block.chars().count() <= max {
        return block.to_owned();
    }
    cut(block.trim_end(), max - 1) + "\n"
}

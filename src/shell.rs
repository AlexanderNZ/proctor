//! Shell command lines: split a command into simple commands and read the
//! program of each one. Pure functions, no I/O.
//!
//! The rules follow POSIX for quotes and escapes. A command is divided at `;`,
//! `&`, `|`, `(`, `)`, a backtick and a newline, outside quotes.

use std::iter::Peekable;
use std::str::Chars;

/// A command line with a quote that never closes. It cannot be classified.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnclosedQuote;

/// The characters that end a simple command when they are outside quotes.
const SEPARATORS: [char; 7] = [';', '&', '|', '(', ')', '`', '\n'];

/// The words of each simple command of `command`. A segment with no word is
/// left out.
///
/// # Errors
///
/// Returns [`UnclosedQuote`] when a single or double quote has no closing
/// quote.
pub fn segments(command: &str) -> Result<Vec<Vec<String>>, UnclosedQuote> {
    let mut lexer = Lexer::default();
    let mut chars = command.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\'' => {
                lexer.in_word = true;
                // proctor: allow no-endless-loop: each pass takes one character from the finite command, and the loop returns at the closing quote or at the end
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(inner) => lexer.word.push(inner),
                        None => return Err(UnclosedQuote),
                    }
                }
            }
            '"' => {
                lexer.in_word = true;
                // proctor: allow no-endless-loop: each pass takes one character from the finite command, and the loop returns at the closing quote or at the end
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') => double_quoted_escape(&mut chars, &mut lexer.word),
                        Some(inner) => lexer.word.push(inner),
                        None => return Err(UnclosedQuote),
                    }
                }
            }
            '\\' => match chars.next() {
                Some('\n') => {}
                Some(escaped) => {
                    lexer.in_word = true;
                    lexer.word.push(escaped);
                }
                None => {
                    lexer.in_word = true;
                    lexer.word.push('\\');
                }
            },
            ' ' | '\t' | '\r' => lexer.end_word(),
            separator if SEPARATORS.contains(&separator) => lexer.end_segment(),
            other => {
                lexer.in_word = true;
                lexer.word.push(other);
            }
        }
    }
    lexer.end_segment();
    Ok(lexer.segments)
}

/// Read what follows a backslash inside double quotes into `word`: a newline joins the two
/// lines, `$`, a backtick, `"` and `\` are the character itself, and any other character keeps
/// the backslash.
fn double_quoted_escape(chars: &mut Peekable<Chars<'_>>, word: &mut String) {
    match chars.peek().copied() {
        Some('\n') => {
            let _ = chars.next();
        }
        Some(escaped @ ('$' | '`' | '"' | '\\')) => {
            word.push(escaped);
            let _ = chars.next();
        }
        Some(_) | None => word.push('\\'),
    }
}

#[derive(Default)]
struct Lexer {
    segments: Vec<Vec<String>>,
    segment: Vec<String>,
    word: String,
    /// True after a quote even when the word is empty: `""` is an empty word.
    in_word: bool,
}

impl Lexer {
    fn end_word(&mut self) {
        if self.in_word {
            self.segment.push(std::mem::take(&mut self.word));
            self.in_word = false;
        }
    }

    fn end_segment(&mut self) {
        self.end_word();
        if !self.segment.is_empty() {
            self.segments.push(std::mem::take(&mut self.segment));
        }
    }
}

/// `NAME=value`, with an ASCII identifier as the name.
fn is_assignment(word: &str) -> bool {
    let Some((name, _)) = word.split_once('=') else {
        return false;
    };
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|first| first == '_' || first.is_ascii_alphabetic())
        && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}

/// The words of a segment from the program on: leading `NAME=value` words are
/// skipped, and the program is the base name of the first word.
#[must_use]
pub fn program_words(segment: &[String]) -> Vec<String> {
    let mut words = segment
        .iter()
        .skip_while(|word| is_assignment(word))
        .map(String::as_str);
    let Some(program) = words.next() else {
        return Vec::new();
    };
    let base = program.rsplit('/').next().unwrap_or(program);
    std::iter::once(base)
        .chain(words)
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(command: &str) -> Vec<Vec<String>> {
        segments(command).unwrap()
    }

    fn strings(parts: &[&str]) -> Vec<String> {
        parts.iter().map(|part| (*part).to_owned()).collect()
    }

    #[test]
    fn each_separator_starts_a_new_segment() {
        for separator in [";", "&&", "&", "|", "||", "\n", "`"] {
            let command = format!("a{separator}b");
            assert_eq!(
                words(&command),
                vec![strings(&["a"]), strings(&["b"])],
                "separator {separator:?}"
            );
        }
        assert_eq!(
            words("echo $(rg -l main)"),
            vec![strings(&["echo", "$"]), strings(&["rg", "-l", "main"])]
        );
    }

    #[test]
    fn a_separator_inside_quotes_stays_in_the_word() {
        assert_eq!(
            words("echo 'a;b' \"c|d\" e\\;f"),
            vec![strings(&["echo", "a;b", "c|d", "e;f"])]
        );
    }

    #[test]
    fn single_quotes_keep_a_backslash() {
        assert_eq!(words(r"echo 'a\b'"), vec![strings(&["echo", r"a\b"])]);
    }

    #[test]
    fn double_quotes_escape_only_four_characters_and_a_newline() {
        assert_eq!(
            words(r#"echo "a\"b" "c\\d" "e\$f" "g\`h" "i\jk""#),
            vec![strings(&["echo", "a\"b", "c\\d", "e$f", "g`h", r"i\jk"])]
        );
        assert_eq!(words("echo \"a\\\nb\""), vec![strings(&["echo", "ab"])]);
    }

    #[test]
    fn a_backslash_newline_joins_the_lines_and_a_trailing_backslash_stays() {
        assert_eq!(words("rg \\\nmain"), vec![strings(&["rg", "main"])]);
        assert_eq!(words("echo a\\"), vec![strings(&["echo", "a\\"])]);
    }

    #[test]
    fn an_empty_quoted_word_is_a_word() {
        assert_eq!(
            words("echo '' \"\" x"),
            vec![strings(&["echo", "", "", "x"])]
        );
    }

    #[test]
    fn quoted_text_joins_the_text_beside_it() {
        assert_eq!(words("ec'h'\"o\" x"), vec![strings(&["echo", "x"])]);
    }

    #[test]
    fn spaces_tabs_and_carriage_returns_divide_words() {
        assert_eq!(words("a \t\r b"), vec![strings(&["a", "b"])]);
    }

    #[test]
    fn an_empty_command_and_an_empty_segment_give_no_segment() {
        assert_eq!(words(""), Vec::<Vec<String>>::new());
        assert_eq!(words(" ; ; "), Vec::<Vec<String>>::new());
    }

    #[test]
    fn an_unclosed_quote_cannot_be_classified() {
        assert_eq!(segments("grep 'main"), Err(UnclosedQuote));
        assert_eq!(segments("grep \"main"), Err(UnclosedQuote));
        assert_eq!(segments("grep \"main\\\""), Err(UnclosedQuote));
    }

    #[test]
    fn the_program_skips_assignments_and_takes_the_base_name() {
        assert_eq!(
            program_words(&strings(&[
                "LC_ALL=C",
                "_X1=2",
                "/usr/bin/grep",
                "-r",
                "main"
            ])),
            strings(&["grep", "-r", "main"])
        );
    }

    #[test]
    fn a_word_that_is_not_an_assignment_is_the_program() {
        for word in ["=x", "1A=b", "a-b=c", "a b=c", "grep"] {
            assert_eq!(program_words(&strings(&[word, "x"])), strings(&[word, "x"]));
        }
    }

    #[test]
    fn a_segment_of_assignments_only_has_no_program() {
        assert_eq!(program_words(&strings(&["A=1"])), Vec::<String>::new());
        assert_eq!(program_words(&[]), Vec::<String>::new());
    }
}

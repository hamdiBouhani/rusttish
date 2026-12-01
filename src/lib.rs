//! Core parsing and summary types for the `rusttish` log analyzer.
//!
//! This module deliberately contains no file or command-line I/O.  Callers
//! provide log text as a string slice, and [`parse_entries`] returns entries
//! that borrow their message text from that input.  This makes the parser easy
//! to test and avoids copying the message for every log line.
//!
//! # For Go developers
//!
//! If you are familiar with Go, read Rust lifetimes as a compile-time safety
//! rule that replaces some checks Go would rely on garbage collection to solve.
//! In Go, a slice or string reference can remain in a value after its source
//! string is no longer reachable, because the garbage collector keeps source
//! memory alive.  In Rust, lifetimes tell the compiler exactly how source data
//! and borrowed data relate, so invalid references are rejected at compile time.

use std::error::Error;
use std::fmt;

/// A supported log severity level.
///
/// Each variant represents one accepted text label.  Deriving `Debug` makes the
/// value printable for debugging, `Clone` and `Copy` allow inexpensive
/// transfers of the small enum value, and `PartialEq`/`Eq` allow exact
/// comparisons in tests and application code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The `DEBUG` text label.
    Debug,
    /// The `INFO` text label.
    Info,
    /// The `WARN` text label.
    Warn,
    /// The `ERROR` text label.
    Error,
}

/// A parsed entry from one non-blank input line.
///
/// `message` is an `&str`, so it borrows text from the original input rather
/// than allocating and owning a separate `String`.  The lifetime `'a` links
/// that borrow to the lifetime of the input slice supplied to [`parse_entries`].
///
/// # What does `'a` mean?
///
/// `'a` is a **lifetime parameter**: a name representing how long the borrowed
/// message is valid.  It is declared by `LogEntry<'a>` and used by
/// `pub message: &'a str`.
///
/// - `'a` is not a memory duration or a value.
/// - A lifetime name always starts with an apostrophe.
/// - `'a` can represent the lifetime of a local variable, a function call, or
///   another borrow.  It does not choose a fixed lifetime.
/// - The lifetime may be long or short.  The compiler determines the shortest
///   valid lifetime that still keeps all borrows safe.
///
/// This is the expanded reading of the type:
///
/// ```text
/// LogEntry<'a>
///     │    │
///     │    └─ lifetime parameter: "some borrow duration"
///     └────── name of the struct
/// ```
///
/// For the message field:
///
/// ```text
/// &'a str
/// │  └── borrowed string slice
/// └───── borrow valid for lifetime 'a
/// ```
///
/// # Example
///
/// `parse_entries` gives every returned entry the lifetime of `input`.  As long
/// as `input` remains alive, `entry.message` may borrow text from it.
///
/// For a Go developer, think of it as:
///
/// ```text
/// input ───── owns text in memory
///              │
///              └─ message ─ borrows a view of that text
/// ```
///
/// Unlike Go, Rust does not need garbage collection to keep `input` alive.
/// Instead, the compiler uses `'a` to prevent `message` from being used after
/// `input` has been released.
///
/// ```
/// use rusttish::{parse_entries, Level};
///
/// let input = String::from("INFO: server started");
/// let entries = parse_entries(&input).unwrap();
///
/// assert_eq!(entries.len(), 1);
/// assert_eq!(entries[0].level, Level::Info);
/// assert_eq!(entries[0].message, "server started");
/// ```
///
/// # Lifetime rule
///
/// The input and every entry borrowing from it must follow the usual Rust
/// lifetime rule: the borrowed message cannot outlive the input that owns the
/// text.  Rust rejects this because `input` is dropped before `entries` is used:
///
/// ```compile_fail
/// use rusttish::parse_entries;
///
/// let entries = {
///     let input = String::from("INFO: server started");
///     parse_entries(&input).unwrap()
/// };
///
/// // The `input` String no longer exists, so `entries[0].message` would point
/// // to memory that has already been released.
/// println!("{}", entries[0].message);
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct LogEntry<'a> {
    /// The severity parsed from the text before the first colon.
    pub level: Level,
    /// The trimmed text after the colon.
    ///
    /// `&'a str` means: "a borrowed string slice that is valid for lifetime
    /// `'a`."  The `'a` on this field is the same `'a` declared on
    /// `LogEntry<'a>`.  The parser gives this field the lifetime of the
    /// original `input` slice, so Rust guarantees that `input` remains valid
    /// for as long as this message borrow is used.
    pub message: &'a str,
}

/// Counts of all entries and entries belonging to each level.
///
/// `total` is the number of entries parsed, while the remaining fields count
/// entries with their corresponding [`Level`] value.
#[derive(Debug, PartialEq, Eq)]
pub struct Summary {
    /// Number of entries in the complete result.
    pub total: usize,
    /// Number of `DEBUG` entries.
    pub debug: usize,
    /// Number of `INFO` entries.
    pub info: usize,
    /// Number of `WARN` entries.
    pub warn: usize,
    /// Number of `ERROR` entries.
    pub error: usize,
}

/// An error encountered while parsing input text.
///
/// This enum distinguishes a syntactically malformed line from a well-formed
/// line that uses an unsupported level.  Both variants include the original
/// one-based line number so callers can report a useful location.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// A line has no colon or has an empty message.
    InvalidFormat { line: usize },
    /// A line uses a level other than `DEBUG`, `INFO`, `WARN`, or `ERROR`.
    UnknownLevel { line: usize, level: String },
}

// Implementing `Display` lets `ParseError` be formatted and shown by tools,
// logging code, and the `?`-based CLI error flow.
impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // `line` is captured by reference by the match, but integer fields
            // implement Copy, so it can be formatted directly.
            Self::InvalidFormat { line } => {
                write!(formatter, "line {line}: expected LEVEL: message")
            }
            // `Debug` formatting for `level` adds quotes and escapes around the
            // unexpected text, making values containing spaces or control
            // characters easier to identify.
            Self::UnknownLevel { line, level } => {
                write!(formatter, "line {line}: unknown log level {level:?}")
            }
        }
    }
}

// Standard-library error behavior makes this type usable wherever `Error`
// values are accepted.  `ParseError` has no separate source error to expose.
impl Error for ParseError {}

/// Parses one log entry per non-blank line.
///
/// A line must have the format `LEVEL: message`.  Blank lines, including blank
/// lines containing whitespace, are ignored.  Line numbers remain one-based
/// and include blank lines, so errors point to the user's original position.
///
/// The returned entries borrow `message` slices from `input`.  Consequently,
/// the returned vector cannot outlive `input`.
///
/// # Errors
///
/// Returns [`ParseError::InvalidFormat`] when the colon is missing or the
/// message is empty.  Returns [`ParseError::UnknownLevel`] when the trimmed
/// level is not `DEBUG`, `INFO`, `WARN`, or `ERROR`.
///
/// # Lifetimes for Go developers
///
/// This explicit lifetime parameter makes the dependency clear:
///
/// ```text
/// pub fn parse_entries<'a>(
///     input: &'a str,
/// ) -> Result<Vec<LogEntry<'a>>, ParseError>
/// ```
///
/// - `'a` declares a lifetime name for this function call.
/// - `input: &'a str` means `input` is a borrowed string valid for `'a`.
/// - `Vec<LogEntry<'a>>` means every returned entry borrows text valid for the
///   same lifetime `'a`.
///
/// In Go terms, this is a compiler-checked promise that every returned
/// `message` depends on `input`.  Go lets garbage collection enforce source
/// lifetime; Rust requires the relationship to be represented at compile time.
// Explicit lifetimes are retained here for readability.  Rust can infer the
// same relationship from `&str` and `LogEntry<'_>`, but the named lifetime
// makes the borrow relationship easier to see while learning.
#[allow(clippy::needless_lifetimes)]
pub fn parse_entries<'a>(input: &'a str) -> Result<Vec<LogEntry<'a>>, ParseError> {
    // `lines()` separates the input by line endings.  `enumerate()` supplies
    // a zero-based index; that index is converted to a one-based line number
    // for all user-facing errors.
    input
        .lines()
        .enumerate()
        // Blank lines are skipped, but their zero-based positions still
        // influence later indexes and therefore the reported line numbers.
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            let line_number = index + 1;

            // `split_once(':')` splits at the first colon and allows a colon
            // inside the message to remain in `message`.
            let (level, message) = line
                .split_once(':')
                .ok_or(ParseError::InvalidFormat { line: line_number })?;

            // Ignore surrounding whitespace in the message.
            let message = message.trim();
            if message.is_empty() {
                return Err(ParseError::InvalidFormat { line: line_number });
            }

            // Match the trimmed level text and convert it to the enum used by
            // summaries.  Unknown text is preserved in an owned `String` inside
            // the error because `level` is a borrowed fragment of `input`.
            let level = match level.trim() {
                "DEBUG" => Level::Debug,
                "INFO" => Level::Info,
                "WARN" => Level::Warn,
                "ERROR" => Level::Error,
                level => {
                    return Err(ParseError::UnknownLevel {
                        line: line_number,
                        level: level.to_owned(),
                    });
                }
            };

            // Construct one borrowed entry.  Rust infers the entry lifetime
            // from `message` and the input slice borrowed from `input`.
            Ok(LogEntry { level, message })
        })
        // `collect()` combines every `Ok(LogEntry)` into a vector or stops at
        // the first `Err(ParseError)`.  The `?` in callers propagates that error.
        .collect()
}

/// Counts entries by severity.
///
/// The input slice may contain entries whose messages borrow from a longer
/// lived string, but this function only inspects each entry's `Level`.
/// `total` is initialized directly from the slice length.
pub fn summarize(entries: &[LogEntry<'_>]) -> Summary {
    // Initialize every count before iterating.  This also makes the result
    // shape explicit and avoids separate counter variables.
    let mut summary = Summary {
        total: entries.len(),
        debug: 0,
        info: 0,
        warn: 0,
        error: 0,
    };

    // A shared reference to each entry is sufficient because the summary only
    // reads fields; the original entries are not modified.
    for entry in entries {
        match entry.level {
            Level::Debug => summary.debug += 1,
            Level::Info => summary.info += 1,
            Level::Warn => summary.warn += 1,
            Level::Error => summary.error += 1,
        }
    }

    // Return the completed owned summary by value.  Rust will move it to the
    // caller; no heap allocation is required for this struct.
    summary
}

#[cfg(test)]
mod tests {
    // Import only the library items needed by these tests.  `super` refers to
    // the parent `lib` module, while `super::Summary` is used directly below.
    use super::{parse_entries, summarize, Level, ParseError};

    #[test]
    fn parses_levels_and_borrows_messages() {
        // Colons after the first one belong to the message.  The expected
        // strings prove that surrounding whitespace is removed.
        let input = "INFO: server started\nERROR: request failed: timeout";

        // `unwrap()` is used only in tests where valid input is guaranteed.
        let entries = parse_entries(input).unwrap();

        // Compare both enum values and borrowed message values.
        assert_eq!(entries[0].level, Level::Info);
        assert_eq!(entries[0].message, "server started");
        assert_eq!(entries[1].level, Level::Error);
        assert_eq!(entries[1].message, "request failed: timeout");
    }

    #[test]
    fn skips_blank_lines_without_changing_reported_line_numbers() {
        // Enumerating original input lines means the blank line remains part of
        // line accounting even though it is filtered out of parsing.
        let error = parse_entries("INFO: started\n\nBROKEN").unwrap_err();

        // `BROKEN` is on physical line 3 and is missing the colon and message.
        assert_eq!(error, ParseError::InvalidFormat { line: 3 });
    }

    #[test]
    fn rejects_unknown_levels_with_line_context() {
        // The first line is valid, while `TRACE` demonstrates unknown-level
        // handling on a later line.
        let error = parse_entries("INFO: started\nTRACE: details").unwrap_err();

        // Assert the complete error so both line context and level text are
        // covered.
        assert_eq!(
            error,
            ParseError::UnknownLevel {
                line: 2,
                level: "TRACE".to_owned()
            }
        );
    }

    #[test]
    fn summarizes_each_level() {
        // This input exercises all four level variants once or, for INFO,
        // twice.
        let entries = parse_entries(
            "DEBUG: parsing\nINFO: ready\nWARN: retry\nERROR: failed\nINFO: recovered",
        )
        .unwrap();

        // Construct the exact result expected from the parsed entries.  Equality
        // verifies every field, so a missing or incorrect count fails the test.
        assert_eq!(
            summarize(&entries),
            super::Summary {
                total: 5,
                debug: 1,
                info: 2,
                warn: 1,
                error: 1,
            }
        );
    }
}

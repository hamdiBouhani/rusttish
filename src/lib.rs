use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

#[derive(Debug, PartialEq, Eq)]
pub struct LogEntry<'a> {
    pub level: Level,
    pub message: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Summary {
    pub total: usize,
    pub debug: usize,
    pub info: usize,
    pub warn: usize,
    pub error: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    InvalidFormat { line: usize },
    UnknownLevel { line: usize, level: String },
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat { line } => {
                write!(formatter, "line {line}: expected LEVEL: message")
            }
            Self::UnknownLevel { line, level } => {
                write!(formatter, "line {line}: unknown log level {level:?}")
            }
        }
    }
}

impl Error for ParseError {}

pub fn parse_entries(input: &str) -> Result<Vec<LogEntry<'_>>, ParseError> {
    input
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            let line_number = index + 1;
            let (level, message) = line
                .split_once(':')
                .ok_or(ParseError::InvalidFormat { line: line_number })?;
            let message = message.trim();
            if message.is_empty() {
                return Err(ParseError::InvalidFormat { line: line_number });
            }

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

            Ok(LogEntry { level, message })
        })
        .collect()
}

pub fn summarize(entries: &[LogEntry<'_>]) -> Summary {
    let mut summary = Summary {
        total: entries.len(),
        debug: 0,
        info: 0,
        warn: 0,
        error: 0,
    };

    for entry in entries {
        match entry.level {
            Level::Debug => summary.debug += 1,
            Level::Info => summary.info += 1,
            Level::Warn => summary.warn += 1,
            Level::Error => summary.error += 1,
        }
    }

    summary
}

#[cfg(test)]
mod tests {
    use super::{parse_entries, summarize, Level, ParseError};

    #[test]
    fn parses_levels_and_borrows_messages() {
        let input = "INFO: server started\nERROR: request failed: timeout";

        let entries = parse_entries(input).unwrap();

        assert_eq!(entries[0].level, Level::Info);
        assert_eq!(entries[0].message, "server started");
        assert_eq!(entries[1].level, Level::Error);
        assert_eq!(entries[1].message, "request failed: timeout");
    }

    #[test]
    fn skips_blank_lines_without_changing_reported_line_numbers() {
        let error = parse_entries("INFO: started\n\nBROKEN").unwrap_err();

        assert_eq!(error, ParseError::InvalidFormat { line: 3 });
    }

    #[test]
    fn rejects_unknown_levels_with_line_context() {
        let error = parse_entries("INFO: started\nTRACE: details").unwrap_err();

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
        let entries = parse_entries(
            "DEBUG: parsing\nINFO: ready\nWARN: retry\nERROR: failed\nINFO: recovered",
        )
        .unwrap();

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

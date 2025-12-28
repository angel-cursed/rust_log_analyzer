use crate::log_entry::LogEntry;
use crate::log_level::LogLevel;
use chrono::{DateTime, NaiveTime, Utc};
use regex::Regex;

pub struct LogParser {
    error_pattern: Regex,
    warning_pattern: Regex,
    timestamp_pattern: Regex,
    naive_timestamp_pattern: Regex,
}

impl LogParser {
    pub fn new() -> Self {
        LogParser {
            error_pattern: Regex::new(r"(?i)(error|err|fail|fatal)").unwrap(),
            warning_pattern: Regex::new(r"(?i)(warn|warning|caution)").unwrap(),
            timestamp_pattern: Regex::new(r"(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2})").unwrap(),
            naive_timestamp_pattern: Regex::new(r"(\d{2}:\d{2}:\d{2})").unwrap(),
        }
    }

    pub fn parse_line(&self, line: &str) -> Option<LogEntry> {
        let timestamp = self.extract_timestamp(line)?;
        let level = self.determine_level(line);
        let message = line.trim().to_string();

        Some(LogEntry {
            timestamp,
            level,
            message,
            source: None,
        })
    }

    fn extract_timestamp(&self, line: &str) -> Option<DateTime<Utc>> {
        let captures = self.timestamp_pattern.captures(line);
        if let Some(times) = captures {
            let timestamp_str = times.get(1)?.as_str();
            return DateTime::parse_from_rfc3339(&format!("{}Z", timestamp_str))
                .ok()
                .map(|dt| dt.with_timezone(&Utc));
        }

        let naive_captures = self.naive_timestamp_pattern.captures(line)?;

        let timestamp_str = naive_captures.get(1)?.as_str();
        let time = NaiveTime::parse_from_str(timestamp_str, "%H:%M:%S").ok()?;

        Some(Utc::now().date_naive().and_time(time).and_utc())
    }

    fn determine_level(&self, line: &str) -> LogLevel {
        if self.error_pattern.is_match(line) {
            LogLevel::Error
        } else if self.warning_pattern.is_match(line) {
            LogLevel::Warning
        } else if line.to_lowercase().contains("info") {
            LogLevel::Info
        } else if line.to_lowercase().contains("debug") {
            LogLevel::Debug
        } else {
            LogLevel::Unknown
        }
    }
}

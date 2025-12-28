use serde::Serialize;

use crate::log_entry::LogEntry;
use crate::log_level::LogLevel;

#[derive(Debug, Default, Serialize)]
pub struct LogStatistics {
    pub total_lines: usize,
    pub errors: usize,
    pub warnings: usize,
    pub info: usize,
    pub debug: usize,
    pub unknown: usize,
    pub lines_per_hour: std::collections::HashMap<String, usize>,
}

impl LogStatistics {
    pub fn update(&mut self, entry: &LogEntry) {
        self.total_lines += 1;

        match entry.level {
            LogLevel::Error => self.errors += 1,
            LogLevel::Warning => self.warnings += 1,
            LogLevel::Info => self.info += 1,
            LogLevel::Debug => self.debug += 1,
            LogLevel::Unknown => self.unknown += 1,
        }

        let hour_key = entry.timestamp.format("%Y-%m-%d %H:00").to_string();
        *self.lines_per_hour.entry(hour_key).or_insert(0) += 1;
    }
}

use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use crate::{log_parser::LogParser, log_statistics::LogStatistics};

pub struct LogAnalyzer {
    parser: LogParser,
    statistics: LogStatistics,
}

impl LogAnalyzer {
    pub fn new() -> Self {
        LogAnalyzer {
            parser: LogParser::new(),
            statistics: LogStatistics::default(),
        }
    }

    pub fn analyze_file<P: AsRef<Path>>(
        &mut self,
        path: P,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // <P: AsRef<Path>>  means any type that can be converted to Path
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        for line_result in reader.lines() {
            let line = line_result?;
            if let Some(entry) = self.parser.parse_line(&line) {
                self.statistics.update(&entry);
            }
        }

        Ok(())
    }

    pub fn get_statistics(&self) -> &LogStatistics {
        &self.statistics
    }
}

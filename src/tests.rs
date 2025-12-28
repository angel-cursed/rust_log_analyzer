use crate::{
    log_entry::LogEntry, log_level::LogLevel, log_parser::LogParser, log_statistics::LogStatistics,
};

#[test]
fn test_error_detection() {
    let parser = LogParser::new();
    let entry = parser
        .parse_line("2023-10-01T10:00:00 ERROR Connection failed")
        .unwrap();

    assert!(matches!(entry.level, LogLevel::Error));
    assert!(entry.message.contains("Connection failed"));
}

#[test]
fn timestamp_parsing_error_detection() {
    let parser = LogParser::new();
    let entry = parser
        .parse_line("2025-12-31T23:59:59 Error Connection failed")
        .unwrap();

    let entry2 = parser
        .parse_line("11:52:32 INFO listening on port 8080")
        .unwrap();
}

#[test]
fn test_statistics_update() {
    let mut stats = LogStatistics::default();
    let entry = LogEntry {
        timestamp: chrono::Utc::now(),
        level: LogLevel::Error,
        message: "Test error".to_string(),
        source: None,
    };

    stats.update(&entry);
    assert_eq!(stats.errors, 1);
    assert_eq!(stats.total_lines, 1);
}

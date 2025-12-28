use clap::Parser;
use log_analyzer::{config::Config, file_analyzer::LogAnalyzer, log_statistics::LogStatistics};
use std::error::Error;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::parse();
    let mut analyzer = LogAnalyzer::new();

    println!("Analyzing file: {}", config.file_path);
    analyzer.analyze_file(&config.file_path)?;

    let stats = analyzer.get_statistics();

    println!("\n=== Analyze Results ===");
    println!("Total lines: {}", stats.total_lines);
    println!("Errors: {}", stats.errors);
    println!("Warnings: {}", stats.warnings);

    if config.verbose {
        print_detailed_statistics(stats);
    }

    if let Some(output_path) = config.output {
        save_statistics_json(stats, &output_path)?;
        println!("Statistics saved in: {}", output_path);
    }

    Ok(())
}

fn print_detailed_statistics(stats: &LogStatistics) {
    println!("\n=== Detailed Statistics ===");

    let error_rate = (stats.errors as f64 / stats.total_lines as f64) * 100.0;
    println!("Error rate: {:.2}%", error_rate);
    println!("\nActivity per Hour:");

    let mut hourly_stats: Vec<_> = stats.lines_per_hour.iter().collect();
    hourly_stats.sort_by_key(|&(hour, _)| hour);

    for (hour, count) in hourly_stats {
        println!("  {}: {} lines", hour, count);
    }
}

fn save_statistics_json(
    stats: &LogStatistics,
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(stats)?;
    std::fs::write(path, json)?;
    Ok(())
}

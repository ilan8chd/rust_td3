use clap::Parser;
use regex::Regex;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

/// A log analyzer that extracts insights from log files
#[derive(Parser, Debug)]
#[command(name = "loglyzer")]
#[command(version = "1.0")]
#[command(about = "Analyze log files and extract patterns", long_about = None)]
struct Cli {
    /// Path to the log file to analyze
    #[arg(value_name = "FILE")]
    input: PathBuf,

    /// Output format
    #[arg(short, long, value_enum, default_value = "text")]
    format: OutputFormat,

    /// Show only errors (ERROR level logs)
    #[arg(short, long)]
    errors_only: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Number of top errors to show
    #[arg(short, long, default_value = "5")]
    top: usize,

    /// Search for logs containing specific text
    #[arg(short, long)]
    search: Option<String>,
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum OutputFormat {
    Text,
    Json,
    Csv,
}

#[derive(Debug, Clone)]
struct LogEntry {
    timestamp: String,
    level: LogLevel,
    message: String,
}

#[derive(Debug, Clone, PartialEq)]
enum LogLevel {
    Info,
    Warning,
    Error,
    Debug,
}

impl LogLevel {
    fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "INFO" => Some(LogLevel::Info),
            "WARN" | "WARNING" => Some(LogLevel::Warning),
            "ERROR" => Some(LogLevel::Error),
            "DEBUG" => Some(LogLevel::Debug),
            _ => None,
        }
    }
}

fn parse_log_line(line: &str) -> Option<LogEntry> {
    // Example log format: "2024-01-15 10:30:45 [INFO] Application started"
    let re = Regex::new(r"^(\d{4}-\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2})\s+\[(\w+)\]\s+(.+)$")
        .unwrap();

    re.captures(line).and_then(|caps| {
        Some(LogEntry {
            timestamp: caps.get(1)?.as_str().to_string(),
            level: LogLevel::from_str(caps.get(2)?.as_str())?,
            message: caps.get(3)?.as_str().to_string(),
        })
    })
}

fn read_logs(path: &Path) -> Result<Vec<LogEntry>, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut entries = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if let Some(entry) = parse_log_line(&line) {
            entries.push(entry);
        }
    }

    Ok(entries)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    if cli.verbose {
        println!("Analyzing file: {:?}", cli.input);
        println!("Output format: {:?}", cli.format);
    }

    // Check if file exists
    if !cli.input.exists() {
        eprintln!("❌ Error: File '{}' not found", cli.input.display());
        std::process::exit(1);
    }

    // Read and parse logs
    let entries = read_logs(&cli.input)?;

    if cli.verbose {
        println!("Parsed {} log entries", entries.len());
    }

    // Apply filters
    let mut filtered_entries: Vec<_> = entries.into_iter()
        .filter(|e| !cli.errors_only || e.level == LogLevel::Error)
        .filter(|e| {
            if let Some(ref search) = cli.search {
                e.message.to_lowercase().contains(&search.to_lowercase())
            } else {
                true
            }
        })
        .collect();

    // Display results
    println!("\n📊 Log Analysis Results");
    println!("========================\n");
    println!("Total entries: {}", filtered_entries.len());

    // Count by level
    use std::collections::HashMap;
    let mut level_counts: HashMap<String, usize> = HashMap::new();
    
    for entry in &filtered_entries {
        let level_name = format!("{:?}", entry.level);
        *level_counts.entry(level_name).or_insert(0) += 1;
    }

    println!("\nBreakdown by level:");
    for (level, count) in &level_counts {
        println!("  {}: {}", level, count);
    }

    Ok(())
}
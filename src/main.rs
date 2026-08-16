use clap::Parser;
use reqwest::blocking::Client;
use std::process::exit;
use std::time::Duration;

mod error;
mod model;
mod scrape;

use error::ScrapeError;
use model::Model;
use scrape::all_sources;
use scrape::get_scraper;

#[derive(Parser)]
#[command(name = "model-discovery", version, about = "Scrape free AI model metadata from various sources")]
struct Args {
    /// Source to scrape
    #[arg(value_parser = clap::builder::PossibleValuesParser::new([
        "cerebras", "cloudflare", "cohere", "github", "groq", "kilo", "llm7",
        "mistral", "modal", "nvidia", "ollama", "openrouter", "pollinations",
        "requesty", "all"
    ]))]
    source: String,

    /// Write output JSON to file (default: stdout)
    #[arg(short, long)]
    output: Option<String>,

    /// Output format
    #[arg(short, long, value_enum, default_value = "json")]
    format: OutputFormat,

    /// Pretty-print JSON output
    #[arg(long)]
    pretty: bool,

    /// HTTP request timeout in seconds (default: 30)
    #[arg(long, default_value = "30")]
    timeout: u64,

    /// Custom User-Agent header
    #[arg(long)]
    user_agent: Option<String>,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum OutputFormat {
    Json,
    Jsonl,
}

fn main() {
    let args = Args::parse();
    let timeout = Duration::from_secs(args.timeout);

    let user_agent = args.user_agent.as_deref();

    let client = Client::builder()
        .user_agent(user_agent.unwrap_or("model-discovery/0.1.0"))
        .build();

    let client = match client {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: Failed to create HTTP client: {}", e);
            exit(2);
        }
    };

    let sources: Vec<&str> = if args.source == "all" {
        all_sources()
    } else {
        vec![args.source.as_str()]
    };

    let mut all_models: Vec<Model> = Vec::new();

    for source in sources {
        eprintln!("Scraping source: {}", source);

        let scraper = match get_scraper(source) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Warning: {}", e);
                continue;
            }
        };

        match scraper.scrape(&client, timeout, user_agent) {
            Ok(models) => {
                eprintln!("  Found {} models", models.len());
                all_models.extend(models);
            }
            Err(ScrapeError::Network(e)) => {
                eprintln!("Error (network): {}", e);
                exit(2);
            }
            Err(ScrapeError::Parse(e)) => {
                eprintln!("Error (parse): {}", e);
                exit(1);
            }
            Err(ScrapeError::Io(e)) => {
                eprintln!("Error (io): {}", e);
                exit(3);
            }
        }

        std::thread::sleep(Duration::from_millis(500));
    }

    deduplicate(&mut all_models);

    let output = match args.format {
        OutputFormat::Json => {
            if args.pretty {
                serde_json::to_string_pretty(&all_models)
            } else {
                serde_json::to_string(&all_models)
            }
        }
        OutputFormat::Jsonl => {
            let lines: Vec<String> = all_models
                .iter()
                .map(|m| serde_json::to_string(m).unwrap_or_default())
                .collect();
            Ok(lines.join("\n"))
        }
    };

    let json_output = match output {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error: Failed to serialize output: {}", e);
            exit(1);
        }
    };

    if let Some(output_path) = args.output {
        match std::fs::write(&output_path, json_output) {
            Ok(_) => {
                eprintln!("Output written to {}", output_path);
                exit(0);
            }
            Err(e) => {
                eprintln!("Error: Failed to write output file: {}", e);
                exit(3);
            }
        }
    } else {
        println!("{}", json_output);
        exit(0);
    }
}

fn deduplicate(models: &mut Vec<Model>) {
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    models.retain(|m| seen.insert(m.api_name.clone()));
}

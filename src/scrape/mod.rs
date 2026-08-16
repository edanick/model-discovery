use crate::error::ScrapeError;
use crate::model::Model;
use reqwest::blocking::Client;
use std::time::Duration;

pub mod http;
pub mod params;
pub mod cerebras;
pub mod cloudflare;
pub mod cohere;
pub mod github;
pub mod groq;
pub mod kilo;
pub mod llm7;
pub mod mistral;
pub mod modal;
pub mod nvidia;
pub mod ollama;
pub mod openrouter;
pub mod pollinations;
pub mod requesty;

pub trait Scraper {
    fn source(&self) -> &'static str;
    fn scrape(&self, client: &Client, timeout: Duration, user_agent: Option<&str>) -> Result<Vec<Model>, ScrapeError>;
}

pub fn get_scraper(source: &str) -> Result<Box<dyn Scraper>, ScrapeError> {
    match source {
        "cerebras" => Ok(Box::new(cerebras::CerebrasScraper)),
        "cloudflare" => Ok(Box::new(cloudflare::CloudflareScraper)),
        "cohere" => Ok(Box::new(cohere::CohereScraper)),
        "github" => Ok(Box::new(github::GithubScraper)),
        "groq" => Ok(Box::new(groq::GroqScraper)),
        "kilo" => Ok(Box::new(kilo::KiloScraper)),
        "llm7" => Ok(Box::new(llm7::LLM7Scraper)),
        "mistral" => Ok(Box::new(mistral::MistralScraper)),
        "modal" => Ok(Box::new(modal::ModalScraper)),
        "nvidia" => Ok(Box::new(nvidia::NvidiaScraper)),
        "ollama" => Ok(Box::new(ollama::OllamaScraper)),
        "openrouter" => Ok(Box::new(openrouter::OpenRouterScraper)),
        "pollinations" => Ok(Box::new(pollinations::PollinationsScraper)),
        "requesty" => Ok(Box::new(requesty::RequestyScraper)),
        _ => Err(ScrapeError::Parse(format!("Unknown source: {}", source))),
    }
}

pub fn all_sources() -> Vec<&'static str> {
    vec![
        "cerebras",
        "cloudflare",
        "cohere",
        "github",
        "groq",
        "kilo",
        "llm7",
        "mistral",
        "modal",
        "nvidia",
        "ollama",
        "openrouter",
        "pollinations",
        "requesty",
    ]
}

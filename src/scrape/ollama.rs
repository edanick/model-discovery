use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::{fetch_json, fetch_text};
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct OllamaScraper;

impl crate::scrape::Scraper for OllamaScraper {
    fn source(&self) -> &'static str {
        "ollama"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let api_url = "https://ollama.com/api/models";

        match fetch_json(client, api_url, timeout, user_agent) {
            Ok(json) => parse_ollama_api(&json),
            Err(_) => {
                let html_url = "https://ollama.com/search?c=cloud";
                let html = fetch_text(client, html_url, timeout, user_agent)?;
                parse_ollama_html(&html)
            }
        }
    }
}

fn parse_ollama_api(json: &serde_json::Value) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let data = json.get("data").and_then(|d| d.as_array()).ok_or_else(|| {
        ScrapeError::Parse("Ollama API: missing 'data' array".to_string())
    })?;

    for entry in data {
        let id = entry.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
            ScrapeError::Parse("Ollama API: missing 'id' field".to_string())
        })?;

        let name = entry
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(id)
            .to_string();
        let provider = entry
            .get("publisher")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let slug = id.to_string();
        let url = format!("https://ollama.com/library/{}", slug);

        let context_length = entry
            .get("context_length")
            .or_else(|| entry.get("context_window"))
            .and_then(|v| v.as_u64())
            .map(|v| v as usize);

        let tags: Option<Vec<String>> = entry
            .get("tags")
            .and_then(|t| t.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .filter(|t: &Vec<String>| !t.is_empty());

        models.push(Model {
            source: "ollama".to_string(),
            api_name: id.to_string(),
            slug,
            name,
            provider,
            parameters: extract_parameters(id),
            quantization: None,
            context_length,
            tags,
            free: true,
            deprecated: None,
            url,
        });
    }

    Ok(models)
}

fn parse_ollama_html(html: &str) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let document = Html::parse_document(html);

    let card_selector = Selector::parse("a[href*='/library/'], div[class*='card'], article").unwrap();
    for card in document.select(&card_selector) {
        let href = card.value().attr("href").unwrap_or("");
        if !href.contains("/library/") {
            continue;
        }

        let api_name = href
            .strip_prefix("/library/")
            .unwrap_or(href)
            .trim_end_matches('/')
            .to_string();

        if api_name.is_empty() {
            continue;
        }

        let name = card.text().collect::<String>().trim().to_string();
        let slug = api_name.clone();
        let url = if href.starts_with("http") {
            href.to_string()
        } else {
            format!("https://ollama.com{}", href)
        };

        let provider = extract_provider(&api_name);

        let tags = extract_tags(&name);

        models.push(Model {
            source: "ollama".to_string(),
            parameters: extract_parameters(&api_name),
            api_name,
            slug,
            name,
            provider,
            quantization: None,
            context_length: None,
            tags,
            free: true,
            deprecated: None,
            url,
        });
    }

    Ok(models)
}

fn extract_provider(api_name: &str) -> String {
    let lower = api_name.to_lowercase();
    if lower.contains("llama") {
        "Meta".to_string()
    } else if lower.contains("mistral") {
        "Mistral".to_string()
    } else if lower.contains("gemma") {
        "Google".to_string()
    } else if lower.contains("qwen") {
        "Alibaba Cloud".to_string()
    } else if lower.contains("phi") {
        "Microsoft".to_string()
    } else if lower.contains("deepseek") {
        "DeepSeek".to_string()
    } else if lower.contains("codestral") {
        "Mistral".to_string()
    } else if lower.contains("nomic") {
        "Nomic".to_string()
    } else {
        "Unknown".to_string()
    }
}

fn extract_tags(name: &str) -> Option<Vec<String>> {
    let lower = name.to_lowercase();
    let mut tags = Vec::new();
    if lower.contains("embedding") {
        tags.push("embedding".to_string());
    }
    if lower.contains("code") {
        tags.push("code".to_string());
    }
    if lower.contains("vision") {
        tags.push("vision".to_string());
    }
    if !tags.is_empty() {
        Some(tags)
    } else {
        None
    }
}

use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::{fetch_json_with_auth, fetch_text};
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct GroqScraper;

impl crate::scrape::Scraper for GroqScraper {
    fn source(&self) -> &'static str {
        "groq"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        if let Some(api_key) = std::env::var("GROQ_API_KEY").ok() {
            let api_url = "https://api.groq.com/openai/v1/models";
            match fetch_json_with_auth(
                client,
                api_url,
                timeout,
                user_agent,
                &format!("Bearer {}", api_key),
            ) {
                Ok(json) => {
                    return parse_groq_api(&json, client, timeout, user_agent);
                }
                Err(e) => {
                    eprintln!("Warning: Groq API failed, falling back to HTML: {}", e);
                }
            }
        }

        let html_url = "https://console.groq.com/docs/models";
        let html = fetch_text(client, html_url, timeout, user_agent)?;
        parse_groq_html(&html)
    }
}

fn parse_groq_api(
    json: &serde_json::Value,
    client: &reqwest::blocking::Client,
    timeout: Duration,
    user_agent: Option<&str>,
) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let data = json.get("data").and_then(|d| d.as_array()).ok_or_else(|| {
        ScrapeError::Parse("Groq API: missing 'data' array".to_string())
    })?;

    let free_models = fetch_free_model_names(client, timeout, user_agent)?;

    for entry in data {
        let id = entry.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
            ScrapeError::Parse("Groq API: missing 'id' field".to_string())
        })?;

        if !free_models.iter().any(|m| m == id) {
            continue;
        }

        let name = entry
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or(id)
            .to_string();
        let provider = entry
            .get("owned_by")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let slug = id.to_string();
        let url = format!("https://console.groq.com/docs/models#{}", slug);

        models.push(Model {
            source: "groq".to_string(),
            api_name: id.to_string(),
            slug,
            name,
            provider,
            parameters: extract_parameters(id),
            quantization: None,
            context_length: None,
            tags: None,
            free: true,
            deprecated: None,
            url,
        });
    }

    Ok(models)
}

fn fetch_free_model_names(
    client: &reqwest::blocking::Client,
    timeout: Duration,
    user_agent: Option<&str>,
) -> Result<Vec<String>, ScrapeError> {
    let html_url = "https://console.groq.com/docs/models";
    let html = fetch_text(client, html_url, timeout, user_agent)?;
    let document = Html::parse_document(&html);

    let mut free_models = Vec::new();
    let row_selector = Selector::parse("tr").unwrap();
    for row in document.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&Selector::parse("td").unwrap())
            .map(|c| c.text().collect::<String>().trim().to_string())
            .collect();

        if cells.len() < 3 {
            continue;
        }

        let price = cells.get(2).cloned().unwrap_or_default();
        if price == "$0.00" || price.to_lowercase().contains("free") {
            if let Some(id) = cells.get(0) {
                free_models.push(id.clone());
            }
        }
    }

    Ok(free_models)
}

fn parse_groq_html(html: &str) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let document = Html::parse_document(html);

    let row_selector = Selector::parse("tr").unwrap();
    for row in document.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&Selector::parse("td").unwrap())
            .map(|c| c.text().collect::<String>().trim().to_string())
            .collect();

        if cells.len() < 5 {
            continue;
        }

        let api_name = cells[0].clone();
        let price = cells.get(2).cloned().unwrap_or_default();
        let context_length = cells.get(5).and_then(|s| {
            s.split_whitespace()
                .find_map(|w| w.parse::<usize>().ok())
        });

        let lower_price = price.to_lowercase();
        if lower_price.contains("deprecated") {
            continue;
        }

        if lower_price != "$0.00" && !lower_price.contains("free") {
            continue;
        }

        let slug = api_name.clone();
        let url = format!("https://console.groq.com/docs/models#{}", slug);
        let provider = extract_provider(&api_name);

        models.push(Model {
            source: "groq".to_string(),
            parameters: extract_parameters(&api_name),
            api_name: api_name.clone(),
            slug,
            name: api_name,
            provider,
            quantization: None,
            context_length,
            tags: None,
            free: true,
            deprecated: None,
            url,
        });
    }

    Ok(models)
}

fn extract_provider(api_name: &str) -> String {
    let lower = api_name.to_lowercase();
    if lower.contains("llama") || lower.contains("meta") {
        "Meta".to_string()
    } else if lower.contains("gpt") || lower.contains("openai") {
        "OpenAI".to_string()
    } else if lower.contains("qwen") || lower.contains("alibaba") {
        "Alibaba Cloud".to_string()
    } else if lower.contains("mistral") {
        "Mistral".to_string()
    } else if lower.contains("deepseek") {
        "DeepSeek".to_string()
    } else {
        "Groq".to_string()
    }
}

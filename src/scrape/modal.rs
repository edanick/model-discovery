use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::fetch_text;
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct ModalScraper;

impl crate::scrape::Scraper for ModalScraper {
    fn source(&self) -> &'static str {
        "modal"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let url = "https://modal.com/library";
        let html = fetch_text(client, url, timeout, user_agent)?;
        parse_modal_html(&html)
    }
}

fn parse_modal_html(html: &str) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let document = Html::parse_document(html);

    let card_selector = Selector::parse("div[class*='card'], div[class*='Card'], article, a[href*='/library/']").unwrap();
    for card in document.select(&card_selector) {
        let href = card.value().attr("href").unwrap_or("");
        let text: String = card.text().collect::<String>().trim().to_string();
        if text.is_empty() {
            continue;
        }

        let api_name = if !href.is_empty() {
            href.rsplit('/').next().unwrap_or("").to_string()
        } else {
            slugify(&text)
        };

        if api_name.is_empty() {
            continue;
        }

        let provider = extract_provider(&text);
        let slug = slugify(&api_name);
        let url = if href.starts_with("http") {
            href.to_string()
        } else {
            format!("https://modal.com{}", href)
        };

        let tags = extract_specs(&text);

        models.push(Model {
            source: "modal".to_string(),
            parameters: extract_parameters(&text),
            api_name,
            slug,
            name: text.clone(),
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

fn slugify(text: &str) -> String {
    text.to_lowercase()
        .replace(|c: char| !c.is_alphanumeric() && c != '-' && c != ' ', "-")
        .replace(' ', "-")
        .trim_matches('-')
        .to_string()
}

fn extract_provider(text: &str) -> String {
    let lower = text.to_lowercase();
    if lower.contains("kimi") {
        "Moonshot AI".to_string()
    } else if lower.contains("llama") {
        "Meta".to_string()
    } else if lower.contains("mistral") {
        "Mistral".to_string()
    } else if lower.contains("gemma") {
        "Google".to_string()
    } else if lower.contains("qwen") {
        "Alibaba Cloud".to_string()
    } else if lower.contains("deepseek") {
        "DeepSeek".to_string()
    } else if lower.contains("phi") {
        "Microsoft".to_string()
    } else if lower.contains("gpt") {
        "OpenAI".to_string()
    } else if lower.contains("claude") {
        "Anthropic".to_string()
    } else {
        "Unknown".to_string()
    }
}

fn extract_specs(text: &str) -> Option<Vec<String>> {
    let lower = text.to_lowercase();
    let mut tags = Vec::new();
    if lower.contains("h100") {
        tags.push("H100".to_string());
    }
    if lower.contains("a100") {
        tags.push("A100".to_string());
    }
    if lower.contains("llm") {
        tags.push("LLM".to_string());
    }
    if lower.contains("audio") {
        tags.push("audio".to_string());
    }
    if lower.contains("image") {
        tags.push("image".to_string());
    }
    if lower.contains("embedding") {
        tags.push("embedding".to_string());
    }
    if !tags.is_empty() {
        Some(tags)
    } else {
        None
    }
}

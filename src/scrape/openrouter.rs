use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::{fetch_json, fetch_text};
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct OpenRouterScraper;

impl crate::scrape::Scraper for OpenRouterScraper {
    fn source(&self) -> &'static str {
        "openrouter"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let api_url = "https://openrouter.ai/api/v1/models";

        match fetch_json(client, api_url, timeout, user_agent) {
            Ok(json) => parse_openrouter_api(&json),
            Err(_) => {
                let html_url = "https://openrouter.ai/models?max_output_price=0&output_modalities=text";
                let html = fetch_text(client, html_url, timeout, user_agent)?;
                parse_openrouter_html(&html)
            }
        }
    }
}

fn parse_openrouter_api(json: &serde_json::Value) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let data = json.get("data").and_then(|d| d.as_array()).ok_or_else(|| {
        ScrapeError::Parse("OpenRouter API: missing 'data' array".to_string())
    })?;

    for entry in data {
        let id = entry.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
            ScrapeError::Parse("OpenRouter API: missing 'id' field".to_string())
        })?;

        let pricing = entry.get("pricing").and_then(|p| p.as_object());
        let prompt_price = pricing
            .and_then(|p| p.get("prompt"))
            .and_then(|v| v.as_str())
            .unwrap_or("1");
        let completion_price = pricing
            .and_then(|p| p.get("completion"))
            .and_then(|v| v.as_str())
            .unwrap_or("1");

        if prompt_price != "0" || completion_price != "0" {
            continue;
        }

        let name = entry
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(id)
            .to_string();
        let provider = id.split('/').next().unwrap_or("unknown").to_string();

        let slug = id.split(':').next().unwrap_or(id).to_string();
        let url = format!("https://openrouter.ai/models/{}", slug.replace('/', "-"));

        let context_length = entry
            .get("context_length")
            .and_then(|v| v.as_u64())
            .map(|v| v as usize);

        let tags = Some(vec!["free".to_string()]);

        models.push(Model {
            source: "openrouter".to_string(),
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

fn parse_openrouter_html(html: &str) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let document = Html::parse_document(html);

    let card_selector = Selector::parse("div[class*='card'], div[class*='Card'], article, a[href*='/models/']").unwrap();
    for card in document.select(&card_selector) {
        let href = card.value().attr("href").unwrap_or("");
        let text: String = card.text().collect::<String>().trim().to_string();
        if text.is_empty() {
            continue;
        }

        let api_name = if !href.is_empty() {
            href.rsplit('/').next().unwrap_or("").to_string()
        } else {
            text.replace(|c: char| !c.is_alphanumeric() && c != '-', "-")
        };

        if api_name.is_empty() {
            continue;
        }

        let slug = api_name.split(':').next().unwrap_or(&api_name).to_string();
        let url = if href.starts_with("http") {
            href.to_string()
        } else {
            format!("https://openrouter.ai{}", href)
        };
        let provider = api_name.split('/').next().unwrap_or("unknown").to_string();

        models.push(Model {
            source: "openrouter".to_string(),
            parameters: extract_parameters(&api_name),
            api_name,
            slug,
            name: text.clone(),
            provider,
            quantization: None,
            context_length: None,
            tags: Some(vec!["free".to_string()]),
            free: true,
            deprecated: None,
            url,
        });
    }

    Ok(models)
}

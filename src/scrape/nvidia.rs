use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::{fetch_json, fetch_text};
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct NvidiaScraper;

impl crate::scrape::Scraper for NvidiaScraper {
    fn source(&self) -> &'static str {
        "nvidia"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let api_url = "https://integrate.api.nvidia.com/v1/models";
        let html_url = "https://build.nvidia.com/models?orderBy=dateCreated%3ADESC&label=Coding";

        let html = fetch_text(client, html_url, timeout, user_agent)?;

        let mut models = Vec::new();

        if let Ok(json) = fetch_json(client, api_url, timeout, user_agent) {
            if let Ok(api_models) = parse_nvidia_api(&json) {
                models.extend(api_models);
            }
        }

        let html_models = parse_nvidia_html(&html)?;
        for model in html_models {
            if !models.iter().any(|m| m.api_name == model.api_name) {
                models.push(model);
            }
        }

        Ok(models)
    }
}

fn parse_nvidia_api(json: &serde_json::Value) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let data = json.get("data").and_then(|d| d.as_array()).ok_or_else(|| {
        ScrapeError::Parse("NVIDIA API: missing 'data' array".to_string())
    })?;

    for entry in data {
        let id = entry.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
            ScrapeError::Parse("NVIDIA API: missing 'id' field".to_string())
        })?;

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

        let slug = id.split('/').next_back().unwrap_or(id).to_string();
        let url = format!("https://build.nvidia.com/models/{}", id.replace('/', "-"));

        models.push(Model {
            source: "nvidia".to_string(),
            api_name: id.to_string(),
            slug,
            name,
            provider,
            parameters: extract_parameters(id),
            quantization: None,
            context_length: None,
            tags: Some(vec!["coding".to_string()]),
            free: true,
            deprecated: None,
            url,
        });
    }

    Ok(models)
}

fn parse_nvidia_html(html: &str) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let document = Html::parse_document(html);

    let card_selector = Selector::parse("div[class*='card'], div[class*='Card'], article, a[href*='/models/']").unwrap();
    for card in document.select(&card_selector) {
        let href = card.value().attr("href").unwrap_or("");
        let text: String = card.text().collect::<String>().trim().to_string();
        if text.is_empty() {
            continue;
        }

        let lower = text.to_lowercase();
        if lower.contains("deprecated") || lower.contains("legacy") {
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

        let slug = api_name.split('/').next_back().unwrap_or(&api_name).to_string();
        let url = if href.starts_with("http") {
            href.to_string()
        } else {
            format!("https://build.nvidia.com{}", href)
        };
        let provider = api_name.split('/').next().unwrap_or("unknown").to_string();

        models.push(Model {
            source: "nvidia".to_string(),
            parameters: extract_parameters(&api_name),
            api_name,
            slug,
            name: text.clone(),
            provider,
            quantization: None,
            context_length: None,
            tags: Some(vec!["coding".to_string()]),
            free: true,
            deprecated: None,
            url,
        });
    }

    Ok(models)
}

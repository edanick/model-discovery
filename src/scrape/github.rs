use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::{fetch_json, fetch_text};
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct GithubScraper;

impl crate::scrape::Scraper for GithubScraper {
    fn source(&self) -> &'static str {
        "github"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let api_url = "https://models.github.ai/catalog/models";

        match fetch_json(client, api_url, timeout, user_agent) {
            Ok(json) => parse_github_api(&json),
            Err(_) => {
                let html_url = "https://github.com/marketplace?type=models";
                let html = fetch_text(client, html_url, timeout, user_agent)?;
                parse_github_html(&html)
            }
        }
    }
}

fn parse_github_api(json: &serde_json::Value) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let data = json.get("data").and_then(|d| d.as_array()).or_else(|| {
        if json.is_array() {
            Some(json.as_array().unwrap())
        } else {
            None
        }
    }).ok_or_else(|| {
        ScrapeError::Parse("GitHub API: missing 'data' array".to_string())
    })?;

    for entry in data {
        let id = entry.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
            ScrapeError::Parse("GitHub API: missing 'id' field".to_string())
        })?;

        let name = entry
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(id)
            .to_string();
        let publisher = entry
            .get("publisher")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let slug = id.split('/').next_back().unwrap_or(id).to_string();

        let context_length = entry
            .get("limits")
            .and_then(|l| l.get("max_input_tokens"))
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

        let url = entry
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or(&format!("https://github.com/marketplace/models/{}", id))
            .to_string();

        models.push(Model {
            source: "github".to_string(),
            api_name: id.to_string(),
            slug,
            name,
            provider: publisher,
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

fn parse_github_html(html: &str) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let document = Html::parse_document(html);

    let card_selector = Selector::parse("a[href*='/marketplace/models/']").unwrap();
    for card in document.select(&card_selector) {
        let href = card.value().attr("href").unwrap_or("");
        let api_name = href
            .strip_prefix("/marketplace/models/")
            .unwrap_or(href)
            .trim_end_matches('/')
            .to_lowercase();

        if api_name.is_empty() {
            continue;
        }

        let name = card.text().collect::<String>().trim().to_string();
        let slug = api_name.split('/').next_back().unwrap_or(&api_name).to_string();
        let url = if href.starts_with("http") {
            href.to_string()
        } else {
            format!("https://github.com{}", href)
        };

        let provider = api_name.split('/').next().unwrap_or("unknown").to_string();

        models.push(Model {
            source: "github".to_string(),
            parameters: extract_parameters(&api_name),
            api_name,
            slug,
            name,
            provider,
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

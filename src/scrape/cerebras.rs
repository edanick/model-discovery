use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::{fetch_json, fetch_text};
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct CerebrasScraper;

impl crate::scrape::Scraper for CerebrasScraper {
    fn source(&self) -> &'static str {
        "cerebras"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let api_url = "https://api.cerebras.ai/public/v1/models";

        match fetch_json(client, api_url, timeout, user_agent) {
            Ok(json) => parse_cerebras_api(&json),
            Err(_) => {
                let html_url = "https://inference-docs.cerebras.ai/models/overview";
                let html = fetch_text(client, html_url, timeout, user_agent)?;
                parse_cerebras_html(&html)
            }
        }
    }
}

fn parse_cerebras_api(json: &serde_json::Value) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let data = json.get("data").and_then(|d| d.as_array()).ok_or_else(|| {
        ScrapeError::Parse("Cerebras API: missing 'data' array".to_string())
    })?;

    for entry in data {
        let id = entry.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
            ScrapeError::Parse("Cerebras API: missing 'id' field".to_string())
        })?;

        let slug = id.to_string();
        let name = entry
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(id)
            .to_string();
        let provider = entry
            .get("owned_by")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        let context_length = entry
            .get("limits")
            .and_then(|l| l.get("max_context_length"))
            .and_then(|v| v.as_u64())
            .map(|v| v as usize);

        let quantization = entry
            .get("quantization")
            .and_then(|v| v.as_str())
            .map(|s| s.replace(" (weights only)", "").trim().to_string());

        let tags: Option<Vec<String>> = entry
            .get("capabilities")
            .and_then(|c| c.as_object())
            .map(|caps| {
                let mut tags = Vec::new();
                if caps.get("vision").and_then(|v| v.as_bool()).unwrap_or(false) {
                    tags.push("vision".to_string());
                }
                if caps.get("embedding").and_then(|v| v.as_bool()).unwrap_or(false) {
                    tags.push("embedding".to_string());
                }
                tags
            })
            .filter(|t| !t.is_empty());

        let deprecated = entry.get("deprecated").and_then(|v| v.as_bool());

        let url = format!("https://inference-docs.cerebras.ai/models/{}", slug);

        models.push(Model {
            source: "cerebras".to_string(),
            api_name: id.to_string(),
            slug,
            name,
            provider,
            parameters: extract_parameters(id),
            quantization,
            context_length,
            tags,
            free: false,
            deprecated,
            url,
        });
    }

    Ok(models)
}

fn parse_cerebras_html(html: &str) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let document = Html::parse_document(html);

    let row_selector = Selector::parse("tr").unwrap();
    for row in document.select(&row_selector) {
        let cells: Vec<String> = row
            .select(&Selector::parse("td").unwrap())
            .map(|c| c.text().collect::<String>().trim().to_string())
            .collect();

        if cells.len() < 2 {
            continue;
        }

        let api_name = cells[0].clone();
        let name = cells[1].clone();
        let slug = api_name.clone();
        let url = format!("https://inference-docs.cerebras.ai/models/{}", slug);
        let provider = "cerebras".to_string();

        let parameters = if cells.len() > 2 {
            let params = cells[2].trim().to_lowercase();
            if params.contains("billion") || params.contains("b") {
                Some(params.replace("billion", "B").trim().to_string())
            } else {
                None
            }
        } else {
            None
        };

        if cells.iter().any(|c| c.to_lowercase().contains("deprecated")) {
            continue;
        }

        models.push(Model {
            source: "cerebras".to_string(),
            api_name,
            slug,
            name,
            provider,
            parameters,
            quantization: None,
            context_length: None,
            tags: None,
            free: false,
            deprecated: None,
            url,
        });
    }

    Ok(models)
}

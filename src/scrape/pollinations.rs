use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::fetch_json;
use crate::scrape::params::extract_parameters;
use std::time::Duration;

pub struct PollinationsScraper;

impl crate::scrape::Scraper for PollinationsScraper {
    fn source(&self) -> &'static str {
        "pollinations"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let api_url = "https://gen.pollinations.ai/models";
        let json = fetch_json(client, api_url, timeout, user_agent)?;
        parse_pollinations_api(&json)
    }
}

fn parse_pollinations_api(json: &serde_json::Value) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let data = json.get("data").and_then(|d| d.as_array()).or_else(|| {
        if json.is_array() {
            Some(json.as_array().unwrap())
        } else {
            None
        }
    }).ok_or_else(|| {
        ScrapeError::Parse("Pollinations API: missing 'data' array".to_string())
    })?;

    for entry in data {
        let output_modalities = entry
            .get("output_modalities")
            .and_then(|m| m.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        if !output_modalities.iter().any(|m| m == "text") {
            continue;
        }

        let name_field = entry.get("name").and_then(|v| v.as_str()).ok_or_else(|| {
            ScrapeError::Parse("Pollinations API: missing 'name' field".to_string())
        })?;

        let title = entry.get("title").and_then(|v| v.as_str()).unwrap_or(name_field).to_string();
        let brand = entry.get("brand").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();

        let slug = name_field.replace(|c: char| !c.is_alphanumeric() && c != '-', "-");
        let url = format!("https://gen.pollinations.ai/models#{}", slug);

        let context_length = entry
            .get("context_length")
            .and_then(|v| v.as_u64())
            .map(|v| v as usize);

        let tags: Option<Vec<String>> = entry
            .get("category")
            .and_then(|v| v.as_str())
            .map(|s| vec![s.to_string()]);

        models.push(Model {
            source: "pollinations".to_string(),
            api_name: name_field.to_string(),
            slug,
            name: title,
            provider: brand,
            parameters: extract_parameters(name_field),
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

use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::fetch_json;
use crate::scrape::params::extract_parameters;
use std::time::Duration;

pub struct RequestyScraper;

impl crate::scrape::Scraper for RequestyScraper {
    fn source(&self) -> &'static str {
        "requesty"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let api_url = "https://router.requesty.ai/v1/models";
        let json = fetch_json(client, api_url, timeout, user_agent)?;
        parse_requesty_api(&json)
    }
}

fn parse_requesty_api(json: &serde_json::Value) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let data = json.get("data").and_then(|d| d.as_array()).ok_or_else(|| {
        ScrapeError::Parse("Requesty API: missing 'data' array".to_string())
    })?;

    for entry in data {
        let id = entry.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
            ScrapeError::Parse("Requesty API: missing 'id' field".to_string())
        })?;

        let input_price = entry.get("input_price").and_then(|v| v.as_f64()).unwrap_or(-1.0);
        let output_price = entry.get("output_price").and_then(|v| v.as_f64()).unwrap_or(-1.0);

        if input_price != 0.0 || output_price != 0.0 {
            continue;
        }

        let provider = id.split('/').next().unwrap_or("unknown").to_string();
        let slug = id.split(':').next().unwrap_or(id).to_string();
        let url = format!("https://www.requesty.ai/models/{}", slug.replace('/', "-"));

        let context_length = entry
            .get("context_window")
            .and_then(|v| v.as_u64())
            .map(|v| v as usize);

        models.push(Model {
            source: "requesty".to_string(),
            api_name: id.to_string(),
            slug,
            name: id.to_string(),
            provider,
            parameters: extract_parameters(id),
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

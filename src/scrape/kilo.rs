use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::{fetch_json, fetch_text};
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct KiloScraper;

impl crate::scrape::Scraper for KiloScraper {
    fn source(&self) -> &'static str {
        "kilo"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let api_url = "https://api.kilo.ai/api/gateway/models";

        match fetch_json(client, api_url, timeout, user_agent) {
            Ok(json) => parse_kilo_api(&json),
            Err(_) => {
                let html_url = "https://kilo.ai/docs/gateway/models-and-providers";
                let html = fetch_text(client, html_url, timeout, user_agent)?;
                parse_kilo_html(&html)
            }
        }
    }
}

fn parse_kilo_api(json: &serde_json::Value) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let data = json.get("data").and_then(|d| d.as_array()).ok_or_else(|| {
        ScrapeError::Parse("Kilo API: missing 'data' array".to_string())
    })?;

    for entry in data {
        let id = entry.get("id").and_then(|v| v.as_str()).ok_or_else(|| {
            ScrapeError::Parse("Kilo API: missing 'id' field".to_string())
        })?;

        if !id.ends_with(":free") {
            continue;
        }

        if id.starts_with("kilo-auto/") {
            continue;
        }

        let name = entry
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(id)
            .to_string();
        let provider = entry
            .get("provider")
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| {
                id.split('/').next().unwrap_or("unknown")
            })
            .to_string();

        let slug = id.split(':').next().unwrap_or(id).to_string();
        let url = format!("https://kilo.ai/docs/gateway/models-and-providers#{}", slug);

        let context_length = entry
            .get("context_window")
            .and_then(|v| v.as_u64())
            .map(|v| v as usize);

        models.push(Model {
            source: "kilo".to_string(),
            api_name: id.to_string(),
            slug,
            name,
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

fn parse_kilo_html(html: &str) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let document = Html::parse_document(html);

    let table_selector = Selector::parse("table").unwrap();
    let tables: Vec<_> = document.select(&table_selector).collect();

    let mut in_free_table = false;
    for table in tables {
        let caption = table
            .select(&Selector::parse("caption").unwrap())
            .next()
            .map(|c| c.text().collect::<String>().to_lowercase())
            .unwrap_or_default();

        if caption.contains("free") {
            in_free_table = true;
        } else if caption.contains("popular") {
            in_free_table = false;
        }

        if !in_free_table {
            continue;
        }

        let rows: Vec<_> = table
            .select(&Selector::parse("tr").unwrap())
            .collect();
        for row in rows.iter().skip(1) {
            let cells: Vec<String> = row
                .select(&Selector::parse("td").unwrap())
                .map(|c| c.text().collect::<String>().trim().to_string())
                .collect();

            if cells.len() < 2 {
                continue;
            }

            let api_name = cells.get(0).cloned().unwrap_or_default();
            if api_name.is_empty() || !api_name.ends_with(":free") {
                continue;
            }

            if api_name.starts_with("kilo-auto/") {
                continue;
            }

            let slug = api_name.split(':').next().unwrap_or(&api_name).to_string();
            let url = format!("https://kilo.ai/docs/gateway/models-and-providers#{}", slug);
            let provider = api_name.split('/').next().unwrap_or("unknown").to_string();

            models.push(Model {
                source: "kilo".to_string(),
                api_name: api_name.clone(),
                slug,
                name: cells.get(1).cloned().unwrap_or_else(|| api_name.clone()),
                provider,
                parameters: extract_parameters(&api_name),
                quantization: None,
                context_length: None,
                tags: None,
                free: true,
                deprecated: None,
                url,
            });
        }
    }

    Ok(models)
}

use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::fetch_text;
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct CohereScraper;

impl crate::scrape::Scraper for CohereScraper {
    fn source(&self) -> &'static str {
        "cohere"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let url = "https://docs.cohere.com/docs/models";
        let html = fetch_text(client, url, timeout, user_agent)?;
        parse_cohere_html(&html)
    }
}

fn parse_cohere_html(html: &str) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let document = Html::parse_document(html);

    let table_selector = Selector::parse("table").unwrap();
    let tables: Vec<_> = document.select(&table_selector).collect();

    for table in tables {
        let rows: Vec<_> = table
            .select(&Selector::parse("tr").unwrap())
            .collect();
        for row in rows.iter().skip(1) {
            let cells: Vec<String> = row
                .select(&Selector::parse("td, th").unwrap())
                .map(|c| c.text().collect::<String>().trim().to_string())
                .collect();

            if cells.is_empty() {
                continue;
            }

            let row_text = cells.join(" ");
            let lower = row_text.to_lowercase();
            if lower.contains("deprecated") || lower.contains("legacy") || lower.contains("retired") {
                continue;
            }

            let api_name = cells.get(0).cloned().unwrap_or_default();
            if api_name.is_empty() || !api_name.contains("-") {
                continue;
            }

            let name = cells.get(0).cloned().unwrap_or_else(|| api_name.clone());
            let slug = api_name.replace(|c: char| !c.is_alphanumeric() && c != '-', "-");

            let context_length = cells.get(1).and_then(|s| {
                s.split_whitespace()
                    .find_map(|w| w.parse::<usize>().ok())
            });

            let url = format!("https://docs.cohere.com/docs/models#{}", slug);

            models.push(Model {
                source: "cohere".to_string(),
                parameters: extract_parameters(&api_name),
                api_name,
                slug,
                name,
                provider: "cohere".to_string(),
                quantization: None,
                context_length,
                tags: None,
                free: true,
                deprecated: None,
                url,
            });
        }
    }

    if models.is_empty() {
        let card_selector = Selector::parse("a, [data-testid='card']").unwrap();
        for card in document.select(&card_selector) {
            let text: String = card.text().collect::<String>().trim().to_string();
            if text.is_empty() {
                continue;
            }
            let lower = text.to_lowercase();
            if lower.contains("deprecated") || lower.contains("legacy") || lower.contains("retired") {
                continue;
            }

            let api_name = text.split_whitespace().next().unwrap_or("").to_string();
            if api_name.is_empty() {
                continue;
            }

            let slug = api_name.replace(|c: char| !c.is_alphanumeric() && c != '-', "-");
            let url = format!("https://docs.cohere.com/docs/models#{}", slug);

            models.push(Model {
                source: "cohere".to_string(),
                parameters: extract_parameters(&api_name),
                api_name,
                slug,
                name: text.clone(),
                provider: "cohere".to_string(),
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

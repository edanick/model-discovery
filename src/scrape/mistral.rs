use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::fetch_text;
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct MistralScraper;

impl crate::scrape::Scraper for MistralScraper {
    fn source(&self) -> &'static str {
        "mistral"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let url = "https://mistral.ai/models/";
        let html = fetch_text(client, url, timeout, user_agent)?;
        parse_mistral_html(&html)
    }
}

fn parse_mistral_html(html: &str) -> Result<Vec<Model>, ScrapeError> {
    let mut models = Vec::new();
    let document = Html::parse_document(html);

    let known_models = [
        ("mistral-large-latest", "Mistral Large"),
        ("mistral-small-latest", "Mistral Small"),
        ("codestral-latest", "Codestral"),
        ("ministral-8b-latest", "Ministral 8B"),
        ("mistral-embed", "Mistral Embed"),
        ("open-mistral-nemo", "Mistral Nemo"),
        ("open-mixtral-8x7b", "Mixtral 8x7B"),
        ("open-mistral-7b", "Mistral 7B"),
    ];

    for (api_name, name) in &known_models {
        if let Some(model) = find_mistral_model(&document, api_name, name) {
            models.push(model);
        }
    }

    Ok(models)
}

fn find_mistral_model(document: &Html, api_name: &str, name: &str) -> Option<Model> {
    let selector = Selector::parse("div, article, section, p, span, li, h1, h2, h3, h4, h5, h6").unwrap();
    let mut found_text = None;
    for element in document.select(&selector) {
        let text: String = element.text().collect::<String>();
        if text.to_lowercase().contains(api_name) {
            found_text = Some(text);
            break;
        }
    }

    let context_length = found_text.and_then(|t| extract_context_length(&t));

    Some(Model {
        source: "mistral".to_string(),
        api_name: api_name.to_string(),
        slug: api_name.replace(|c: char| !c.is_alphanumeric() && c != '-', "-"),
        name: name.to_string(),
        provider: "Mistral".to_string(),
        parameters: extract_parameters(api_name),
        quantization: None,
        context_length,
        tags: Some(vec!["open".to_string()]),
        free: true,
        deprecated: None,
        url: "https://mistral.ai/models/".to_string(),
    })
}

fn extract_context_length(text: &str) -> Option<usize> {
    let lower = text.to_lowercase();
    if lower.contains("32k") || lower.contains("32768") {
        return Some(32768);
    }
    if lower.contains("128k") || lower.contains("131072") {
        return Some(131072);
    }
    if lower.contains("8k") || lower.contains("8192") {
        return Some(8192);
    }
    if lower.contains("24k") || lower.contains("24576") {
        return Some(24576);
    }
    if lower.contains("16k") || lower.contains("16384") {
        return Some(16384);
    }
    None
}

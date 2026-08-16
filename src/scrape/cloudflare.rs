use crate::error::ScrapeError;
use crate::model::Model;
use crate::scrape::http::fetch_text;
use crate::scrape::params::extract_parameters;
use scraper::{Html, Selector};
use std::time::Duration;

pub struct CloudflareScraper;

impl crate::scrape::Scraper for CloudflareScraper {
    fn source(&self) -> &'static str {
        "cloudflare"
    }

    fn scrape(
        &self,
        client: &reqwest::blocking::Client,
        timeout: Duration,
        user_agent: Option<&str>,
    ) -> Result<Vec<Model>, ScrapeError> {
        let mut models = Vec::new();
        let mut current_url = "https://developers.cloudflare.com/workers-ai/models/".to_string();

        loop {
            let resp = fetch_text(client, &current_url, timeout, user_agent)?;
            let html = Html::parse_document(&resp);

            let card_selector = Selector::parse("a").unwrap();
            for element in html.select(&card_selector) {
                if let Some(model) = parse_cloudflare_card(&element) {
                    models.push(model);
                }
            }

            let next_selector = Selector::parse("a[rel='next']").unwrap();
            let next_link = html.select(&next_selector).next();
            match next_link {
                Some(el) => {
                    if let Some(href) = el.value().attr("href") {
                        current_url = if href.starts_with("http") {
                            href.to_string()
                        } else {
                            format!("https://developers.cloudflare.com{}", href)
                        };
                    } else {
                        break;
                    }
                }
                None => break,
            }

            std::thread::sleep(Duration::from_millis(500));
        }

        Ok(models)
    }
}

fn parse_cloudflare_card(element: &scraper::ElementRef) -> Option<Model> {
    let href = element.value().attr("href")?;
    if !href.contains("/workers-ai/models/") {
        return None;
    }

    let text: String = element.text().collect::<String>();
    if !text.contains("@cf/") {
        return None;
    }

    let api_name = extract_api_name(&text)?;
    if !api_name.starts_with("@cf/") {
        return None;
    }

    let slug = href.rsplit('/').next()?.to_string();
    let name = extract_name(&text)?;
    let provider = api_name.strip_prefix("@cf/")?.split('/').next()?.to_string();
    let url = if href.starts_with("http") {
        href.to_string()
    } else {
        format!("https://developers.cloudflare.com{}", href)
    };

    Some(Model {
        source: "cloudflare".to_string(),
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
    })
}

fn extract_api_name(text: &str) -> Option<String> {
    let start = text.find("@cf/")?;
    let rest = &text[start..];
    let end = rest.find(|c: char| !c.is_alphanumeric() && c != '/' && c != '-' && c != '_' && c != '.')?;
    Some(rest[..end].to_string())
}

fn extract_name(text: &str) -> Option<String> {
    let api_start = text.find("@cf/")?;
    let before = &text[..api_start];
    before.split_whitespace().rev().next().map(|s| s.trim().to_string())
}

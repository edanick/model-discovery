use crate::error::ScrapeError;
use reqwest::blocking::Client;
use std::time::Duration;

pub fn fetch_text(
    client: &Client,
    url: &str,
    timeout: Duration,
    user_agent: Option<&str>,
) -> Result<String, ScrapeError> {
    let mut last_err = None;
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_secs(2u64.pow(attempt as u32 - 1)));
        }
        let mut builder = client.get(url).timeout(timeout);
        if let Some(ua) = user_agent {
            builder = builder.header("User-Agent", ua);
        }
        match builder.send() {
            Ok(resp) => {
                if resp.status().is_success() {
                    return resp.text().map_err(|e| ScrapeError::Network(e.to_string()));
                } else {
                    last_err = Some(ScrapeError::Network(format!("HTTP {}", resp.status())));
                }
            }
            Err(e) => {
                last_err = Some(ScrapeError::Network(e.to_string()));
            }
        }
    }
    Err(last_err.unwrap_or(ScrapeError::Network("Unknown error".to_string())))
}

pub fn fetch_json(
    client: &Client,
    url: &str,
    timeout: Duration,
    user_agent: Option<&str>,
) -> Result<serde_json::Value, ScrapeError> {
    let mut last_err = None;
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_secs(2u64.pow(attempt as u32 - 1)));
        }
        let mut builder = client.get(url).timeout(timeout);
        if let Some(ua) = user_agent {
            builder = builder.header("User-Agent", ua);
        }
        match builder.send() {
            Ok(resp) => {
                if resp.status().is_success() {
                    return resp
                        .json()
                        .map_err(|e| ScrapeError::Parse(e.to_string()));
                } else {
                    last_err = Some(ScrapeError::Network(format!("HTTP {}", resp.status())));
                }
            }
            Err(e) => {
                last_err = Some(ScrapeError::Network(e.to_string()));
            }
        }
    }
    Err(last_err.unwrap_or(ScrapeError::Network("Unknown error".to_string())))
}

pub fn fetch_json_with_auth(
    client: &Client,
    url: &str,
    timeout: Duration,
    user_agent: Option<&str>,
    auth_header: &str,
) -> Result<serde_json::Value, ScrapeError> {
    let mut last_err = None;
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_secs(2u64.pow(attempt as u32 - 1)));
        }
        let mut builder = client.get(url).timeout(timeout);
        if let Some(ua) = user_agent {
            builder = builder.header("User-Agent", ua);
        }
        builder = builder.header("Authorization", auth_header);
        match builder.send() {
            Ok(resp) => {
                if resp.status().is_success() {
                    return resp
                        .json()
                        .map_err(|e| ScrapeError::Parse(e.to_string()));
                } else {
                    last_err = Some(ScrapeError::Network(format!("HTTP {}", resp.status())));
                }
            }
            Err(e) => {
                last_err = Some(ScrapeError::Network(e.to_string()));
            }
        }
    }
    Err(last_err.unwrap_or(ScrapeError::Network("Unknown error".to_string())))
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Model {
    pub source: String,
    pub api_name: String,
    pub slug: String,
    pub name: String,
    pub provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantization: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_length: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    pub free: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deprecated: Option<bool>,
    pub url: String,
}

impl Model {
    pub fn new(
        source: &str,
        api_name: &str,
        slug: &str,
        name: &str,
        provider: &str,
        url: &str,
    ) -> Self {
        Self {
            source: source.to_string(),
            api_name: api_name.to_string(),
            slug: slug.to_string(),
            name: name.to_string(),
            provider: provider.to_string(),
            parameters: None,
            quantization: None,
            context_length: None,
            tags: None,
            free: true,
            deprecated: None,
            url: url.to_string(),
        }
    }
}

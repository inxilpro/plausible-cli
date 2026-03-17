use anyhow::{Context, Result};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::Config;

#[derive(Debug, Serialize)]
pub struct QueryRequest {
    pub site_id: String,
    pub metrics: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_range: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct QueryResponse {
    pub results: Vec<Value>,
    #[serde(default)]
    pub meta: Value,
    #[serde(default)]
    pub query: Value,
}

pub struct PlausibleClient {
    client: Client,
    config: Config,
}

impl PlausibleClient {
    pub fn new(config: Config) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    pub fn query(&self, body: &QueryRequest) -> Result<QueryResponse> {
        let url = format!("{}/api/v2/query", self.config.base_url.trim_end_matches('/'));

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&self.config.api_key)
            .json(body)
            .send()
            .context("Failed to connect to Plausible API. Check your URL and network connection.")?;

        let status = resp.status();
        if !status.is_success() {
            let body_text = resp.text().unwrap_or_default();
            anyhow::bail!("API error (HTTP {}): {}", status.as_u16(), body_text);
        }

        resp.json::<QueryResponse>()
            .context("Failed to parse API response")
    }

    pub fn realtime_visitors(&self) -> Result<u64> {
        let url = format!(
            "{}/api/v1/stats/realtime/visitors?site_id={}",
            self.config.base_url.trim_end_matches('/'),
            &self.config.site_id
        );

        let resp = self
            .client
            .get(&url)
            .bearer_auth(&self.config.api_key)
            .send()
            .context("Failed to connect to Plausible API.")?;

        let status = resp.status();
        if !status.is_success() {
            let body_text = resp.text().unwrap_or_default();
            anyhow::bail!("API error (HTTP {}): {}", status.as_u16(), body_text);
        }

        resp.text()?
            .trim()
            .parse::<u64>()
            .context("Failed to parse realtime visitor count")
    }
}

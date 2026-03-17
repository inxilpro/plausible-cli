use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ConfigFile {
    pub api_key: Option<String>,
    pub site_id: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub api_key: String,
    pub site_id: String,
    pub base_url: String,
}

pub fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("plausible-cli").join("config.toml"))
}

pub fn load_config_file() -> ConfigFile {
    let Some(path) = config_path() else {
        return ConfigFile::default();
    };
    match fs::read_to_string(&path) {
        Ok(contents) => toml::from_str(&contents).unwrap_or_default(),
        Err(_) => ConfigFile::default(),
    }
}

pub fn save_config_file(config: &ConfigFile) -> Result<()> {
    let path = config_path().context("Could not determine config directory")?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let contents = toml::to_string_pretty(config)?;
    fs::write(&path, contents)?;
    Ok(())
}

pub fn resolve_config(
    cli_api_key: Option<&str>,
    cli_site_id: Option<&str>,
    cli_url: Option<&str>,
) -> Result<Config> {
    let file = load_config_file();

    let api_key = cli_api_key
        .map(String::from)
        .or_else(|| std::env::var("PLAUSIBLE_API_KEY").ok())
        .or(file.api_key)
        .context(
            "Missing API key. Set it via --api-key, PLAUSIBLE_API_KEY env var, or run `plausible config set`.",
        )?;

    let site_id = cli_site_id
        .map(String::from)
        .or_else(|| std::env::var("PLAUSIBLE_SITE_ID").ok())
        .or(file.site_id)
        .context(
            "Missing site ID. Set it via --site-id, PLAUSIBLE_SITE_ID env var, or run `plausible config set`.",
        )?;

    let base_url = cli_url
        .map(String::from)
        .or_else(|| std::env::var("PLAUSIBLE_URL").ok())
        .or(file.url)
        .unwrap_or_else(|| "https://plausible.io".to_string());

    Ok(Config {
        api_key,
        site_id,
        base_url,
    })
}

use anyhow::Result;

use crate::config::{config_path, load_config_file, save_config_file, ConfigFile};

pub fn show() -> Result<()> {
    let file = load_config_file();
    let path = config_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "(unknown)".to_string());

    println!("Config file: {path}\n");

    match &file.api_key {
        Some(key) if key.len() > 8 => {
            println!("  api_key  = {}...{}", &key[..4], &key[key.len() - 4..]);
        }
        Some(_) => println!("  api_key  = ****"),
        None => println!("  api_key  = (not set)"),
    }

    println!(
        "  site_id  = {}",
        file.site_id.as_deref().unwrap_or("(not set)")
    );
    println!(
        "  url      = {}",
        file.url.as_deref().unwrap_or("https://plausible.io (default)")
    );

    Ok(())
}

pub fn set(key: &str, value: &str) -> Result<()> {
    let mut file = load_config_file();

    match key {
        "api_key" => file.api_key = Some(value.to_string()),
        "site_id" => file.site_id = Some(value.to_string()),
        "url" => file.url = Some(value.to_string()),
        other => anyhow::bail!("Unknown config key: '{}'. Valid keys: api_key, site_id, url", other),
    }

    save_config_file(&file)?;
    println!("Set {key} in config file.");
    Ok(())
}

pub fn init(api_key: &str, site_id: &str, url: Option<&str>) -> Result<()> {
    let file = ConfigFile {
        api_key: Some(api_key.to_string()),
        site_id: Some(site_id.to_string()),
        url: url.map(String::from),
    };
    save_config_file(&file)?;

    let path = config_path()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "(unknown)".to_string());
    println!("Config saved to {path}");
    Ok(())
}

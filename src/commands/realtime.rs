use anyhow::Result;

use crate::client::PlausibleClient;
use crate::config::Config;
use crate::output::OutputMode;

pub fn run(config: Config, mode: OutputMode) -> Result<()> {
    let client = PlausibleClient::new(config);
    let count = client.realtime_visitors()?;

    match mode {
        OutputMode::Json => {
            println!("{}", serde_json::json!({"visitors": count}));
        }
        OutputMode::Table => {
            println!("Current visitors: {count}");
        }
    }

    Ok(())
}

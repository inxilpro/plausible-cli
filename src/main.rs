mod client;
mod commands;
mod config;
mod output;

use clap::{Parser, Subcommand};

/// Plausible Analytics CLI
///
/// Query your Plausible Analytics data from the command line.
///
/// Examples:
///   plausible query --metrics visitors,pageviews --date 7d
///   plausible query --metrics visitors --dimension visit:country_name --date 30d
///   plausible realtime
///   plausible config
///   plausible config set api_key YOUR_KEY
#[derive(Parser)]
#[command(name = "plausible", version, about, long_about)]
struct Cli {
    /// API key (overrides config file and PLAUSIBLE_API_KEY env var)
    #[arg(long, global = true)]
    api_key: Option<String>,

    /// Site ID (overrides config file and PLAUSIBLE_SITE_ID env var)
    #[arg(long, global = true)]
    site_id: Option<String>,

    /// Base URL for Plausible instance (overrides config file and PLAUSIBLE_URL env var)
    #[arg(long, global = true)]
    url: Option<String>,

    /// Force JSON output
    #[arg(long, global = true)]
    json: bool,

    /// Force table output
    #[arg(long, global = true)]
    table: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Query analytics data (visitors, pageviews, etc.)
    ///
    /// Maps directly to the Plausible Stats API v2 POST /api/v2/query endpoint.
    /// Use --help-metrics or --help-dimensions for available values.
    Query {
        /// Comma-separated metrics (default: visitors)
        ///
        /// Available: visitors, visits, pageviews, views_per_visit,
        /// bounce_rate, visit_duration, events
        #[arg(short, long, default_value = "visitors")]
        metrics: String,

        /// Date range: 7d, 30d, day, month, 6mo, 12mo, year, all, or start,end dates
        #[arg(short, long)]
        date: Option<String>,

        /// Grouping dimension (repeatable). E.g. visit:country_name, event:page, time:day
        #[arg(long)]
        dimension: Vec<String>,

        /// Filter expression (repeatable). E.g. visit:country_name==Germany
        ///
        /// Syntax:
        ///   field==value    → is (exact match, use | for OR: val1|val2)
        ///   field!=value    → is_not
        ///   field~=value    → contains
        #[arg(short, long)]
        filter: Vec<String>,

        /// Order by: metric:asc or metric:desc (repeatable)
        #[arg(long)]
        order_by: Vec<String>,

        /// Maximum number of results
        #[arg(short, long)]
        limit: Option<u32>,

        /// Result offset for pagination
        #[arg(short, long)]
        offset: Option<u32>,

        /// Show available metrics and their descriptions
        #[arg(long)]
        help_metrics: bool,

        /// Show available dimensions and their descriptions
        #[arg(long)]
        help_dimensions: bool,
    },

    /// Get current realtime visitor count
    Realtime,

    /// Show or set configuration
    ///
    /// Without arguments, shows the current configuration.
    /// Use 'set' to update individual config values.
    Config {
        #[command(subcommand)]
        action: Option<ConfigAction>,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Set a config value: plausible config set <KEY> <VALUE>
    Set {
        /// Config key (api_key, site_id, url)
        key: String,
        /// Value to set
        value: String,
    },
    /// Initialize config with all required values
    Init {
        /// API key
        #[arg(long)]
        api_key: String,
        /// Site ID
        #[arg(long)]
        site_id: String,
        /// Base URL (optional)
        #[arg(long)]
        url: Option<String>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let mode = output::detect_mode(cli.json, cli.table);

    match cli.command {
        Command::Query {
            help_metrics: true, ..
        } => {
            commands::query::print_help_metrics();
            return Ok(());
        }
        Command::Query {
            help_dimensions: true,
            ..
        } => {
            commands::query::print_help_dimensions();
            return Ok(());
        }
        Command::Query {
            metrics,
            date,
            dimension,
            filter,
            order_by,
            limit,
            offset,
            ..
        } => {
            let cfg = config::resolve_config(
                cli.api_key.as_deref(),
                cli.site_id.as_deref(),
                cli.url.as_deref(),
            )?;
            commands::query::run(
                cfg,
                &metrics,
                date.as_deref(),
                &dimension,
                &filter,
                &order_by,
                limit,
                offset,
                mode,
            )?;
        }
        Command::Realtime => {
            let cfg = config::resolve_config(
                cli.api_key.as_deref(),
                cli.site_id.as_deref(),
                cli.url.as_deref(),
            )?;
            commands::realtime::run(cfg, mode)?;
        }
        Command::Config { action: None } => {
            commands::config::show()?;
        }
        Command::Config {
            action: Some(ConfigAction::Set { key, value }),
        } => {
            commands::config::set(&key, &value)?;
        }
        Command::Config {
            action: Some(ConfigAction::Init {
                api_key,
                site_id,
                url,
            }),
        } => {
            commands::config::init(&api_key, &site_id, url.as_deref())?;
        }
    }

    Ok(())
}

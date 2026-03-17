use anyhow::Result;
use serde_json::Value;

use crate::client::{PlausibleClient, QueryRequest};
use crate::config::Config;
use crate::output::{self, OutputMode};

pub const AVAILABLE_METRICS: &[(&str, &str)] = &[
    ("visitors", "Unique visitors count"),
    ("visits", "Total visits/sessions count"),
    ("pageviews", "Total pageview count"),
    ("views_per_visit", "Average pageviews per visit"),
    ("bounce_rate", "Bounce rate percentage"),
    ("visit_duration", "Average visit duration in seconds"),
    ("events", "Total event count"),
];

pub const AVAILABLE_DIMENSIONS: &[(&str, &str)] = &[
    ("event:name", "Event name (e.g. pageview, custom events)"),
    ("event:page", "Page path"),
    ("event:hostname", "Hostname"),
    ("visit:entry_page", "Entry page path"),
    ("visit:exit_page", "Exit page path"),
    ("visit:source", "Traffic source"),
    ("visit:referrer", "Full referrer URL"),
    ("visit:utm_medium", "UTM medium parameter"),
    ("visit:utm_source", "UTM source parameter"),
    ("visit:utm_campaign", "UTM campaign parameter"),
    ("visit:utm_content", "UTM content parameter"),
    ("visit:utm_term", "UTM term parameter"),
    ("visit:device", "Device type (Desktop, Mobile, Tablet)"),
    ("visit:browser", "Browser name"),
    ("visit:browser_version", "Browser version"),
    ("visit:os", "Operating system name"),
    ("visit:os_version", "Operating system version"),
    ("visit:country", "Country code (ISO 3166-1 alpha-2)"),
    ("visit:country_name", "Country name"),
    ("visit:region", "Region/state code"),
    ("visit:city", "City name"),
    ("time:hour", "Hour of day"),
    ("time:day", "Date (day granularity)"),
    ("time:week", "Date (week granularity)"),
    ("time:month", "Date (month granularity)"),
];

pub fn print_help_metrics() {
    println!("Available metrics:\n");
    for (name, desc) in AVAILABLE_METRICS {
        println!("  {name:<20} {desc}");
    }
}

pub fn print_help_dimensions() {
    println!("Available dimensions:\n");
    for (name, desc) in AVAILABLE_DIMENSIONS {
        println!("  {name:<25} {desc}");
    }
}

pub fn run(
    config: Config,
    metrics: &str,
    date: Option<&str>,
    dimensions: &[String],
    filters: &[String],
    order_by: &[String],
    limit: Option<u32>,
    offset: Option<u32>,
    mode: OutputMode,
) -> Result<()> {
    let metrics_list: Vec<String> = metrics.split(',').map(|s| s.trim().to_string()).collect();

    let date_range = date.map(|d| parse_date_range(d));

    let parsed_filters = if filters.is_empty() {
        None
    } else {
        Some(filters.iter().map(|f| parse_filter(f)).collect::<Result<Vec<_>>>()?)
    };

    let parsed_order_by = if order_by.is_empty() {
        None
    } else {
        Some(order_by.iter().map(|o| parse_order_by(o)).collect::<Vec<_>>())
    };

    let dims = if dimensions.is_empty() {
        None
    } else {
        Some(dimensions.to_vec())
    };

    let request = QueryRequest {
        site_id: config.site_id.clone(),
        metrics: metrics_list.clone(),
        date_range,
        dimensions: dims.clone(),
        filters: parsed_filters,
        order_by: parsed_order_by,
        limit,
        offset,
    };

    let client = PlausibleClient::new(config);
    let response = client.query(&request)?;

    let dim_list = dims.unwrap_or_default();
    output::print_response(&response, &metrics_list, &dim_list, mode);

    Ok(())
}

fn parse_date_range(date: &str) -> Value {
    match date {
        "day" | "7d" | "30d" | "month" | "6mo" | "12mo" | "year" | "all" => {
            Value::String(date.to_string())
        }
        other if other.contains(',') => {
            let parts: Vec<&str> = other.splitn(2, ',').collect();
            Value::Array(vec![
                Value::String(parts[0].to_string()),
                Value::String(parts[1].to_string()),
            ])
        }
        other => Value::String(other.to_string()),
    }
}

fn parse_filter(filter: &str) -> Result<Value> {
    if let Some(pos) = filter.find("~=") {
        let field = &filter[..pos];
        let value = &filter[pos + 2..];
        Ok(serde_json::json!(["contains", field, [value]]))
    } else if let Some(pos) = filter.find("!==") {
        let field = &filter[..pos];
        let value = &filter[pos + 3..];
        Ok(serde_json::json!(["is_not", field, [value]]))
    } else if let Some(pos) = filter.find("==") {
        let field = &filter[..pos];
        let value = &filter[pos + 2..];
        let values: Vec<&str> = value.split('|').collect();
        Ok(serde_json::json!(["is", field, values]))
    } else if let Some(pos) = filter.find("!=") {
        let field = &filter[..pos];
        let value = &filter[pos + 2..];
        let values: Vec<&str> = value.split('|').collect();
        Ok(serde_json::json!(["is_not", field, values]))
    } else {
        anyhow::bail!(
            "Invalid filter syntax: '{}'. Use field==value, field!=value, or field~=value",
            filter
        );
    }
}

fn parse_order_by(spec: &str) -> Value {
    let parts: Vec<&str> = spec.splitn(2, ':').collect();
    let metric = parts[0];
    let direction = parts.get(1).unwrap_or(&"desc");
    serde_json::json!([[metric, direction]])
}

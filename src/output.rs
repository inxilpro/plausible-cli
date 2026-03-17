use std::io::IsTerminal;

use serde_json::Value;
use tabled::{Table, settings::Style};

use crate::client::QueryResponse;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OutputMode {
    Json,
    Table,
}

pub fn detect_mode(force_json: bool, force_table: bool) -> OutputMode {
    if force_json {
        return OutputMode::Json;
    }
    if force_table {
        return OutputMode::Table;
    }
    if std::io::stdout().is_terminal() {
        OutputMode::Table
    } else {
        OutputMode::Json
    }
}

pub fn print_response(response: &QueryResponse, metrics: &[String], dimensions: &[String], mode: OutputMode) {
    match mode {
        OutputMode::Json => print_json(response),
        OutputMode::Table => print_table(response, metrics, dimensions),
    }
}

fn print_json(response: &QueryResponse) {
    let json = serde_json::to_string_pretty(response).expect("Failed to serialize response");
    println!("{json}");
}

fn print_table(response: &QueryResponse, metrics: &[String], dimensions: &[String]) {
    if response.results.is_empty() {
        println!("No results.");
        return;
    }

    let mut headers: Vec<String> = dimensions.to_vec();
    headers.extend(metrics.iter().cloned());

    let mut rows: Vec<Vec<String>> = Vec::new();

    for result in &response.results {
        let mut row = Vec::new();

        if let Some(dims) = result.get("dimensions").and_then(|d| d.as_array()) {
            for d in dims {
                row.push(format_value(d));
            }
        }

        if let Some(mets) = result.get("metrics").and_then(|m| m.as_array()) {
            for m in mets {
                row.push(format_value(m));
            }
        }

        rows.push(row);
    }

    let mut table_data: Vec<Vec<String>> = Vec::new();
    table_data.push(headers);
    table_data.extend(rows);

    let table = Table::from_iter(table_data)
        .with(Style::rounded())
        .to_string();
    println!("{table}");
}

fn format_value(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Null => "(none)".to_string(),
        Value::Bool(b) => b.to_string(),
        other => other.to_string(),
    }
}

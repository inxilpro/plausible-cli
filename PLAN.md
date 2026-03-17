# Plausible CLI - Implementation Plan

## Overview

Replace the ratatui TUI with a standard CLI using `clap` that outputs plain text and JSON.
The CLI wraps the Plausible Stats API v2 (`POST /api/v2/query`) and is designed for
LLM consumption with structured output and contextual help.

---

## Architecture

```
src/
├── main.rs           # Entry point, clap CLI definition
├── client.rs         # HTTP client for Plausible API
├── config.rs         # Config file + env var loading
├── commands/
│   ├── mod.rs
│   ├── query.rs      # Core query command (maps to /api/v2/query)
│   ├── realtime.rs   # Realtime visitors
│   └── info.rs       # Show current config / site info
└── output.rs         # Output formatting (JSON, table, plain text)
```

## Dependencies

**Remove:** `ratatui`, `crossterm`, `color-eyre`
**Add:**
- `clap` (derive) — CLI arg parsing
- `reqwest` (blocking) — HTTP client
- `serde` / `serde_json` — JSON serialization
- `toml` — Config file parsing
- `dirs` — Find `~/.config` path
- `anyhow` — Error handling
- `tabled` — Simple text table output (human-readable mode)

## Phase 1: Foundation

### Step 1 — Replace dependencies in Cargo.toml
Remove ratatui/crossterm/color-eyre. Add clap/reqwest/serde/serde_json/toml/dirs/anyhow/tabled.

### Step 2 — Config loading (`src/config.rs`)
- Load from `~/.config/plausible-cli/config.toml`:
  ```toml
  api_key = "plausible-api-key"
  site_id = "example.com"
  url = "https://plausible.io"  # optional
  ```
- Env vars override config file: `PLAUSIBLE_API_KEY`, `PLAUSIBLE_SITE_ID`, `PLAUSIBLE_URL`
- Provide clear error messages when required values are missing

### Step 3 — HTTP client (`src/client.rs`)
- Wraps `reqwest::blocking::Client`
- Single method: `query(body: &QueryRequest) -> Result<QueryResponse>`
- Sends POST to `{base_url}/api/v2/query` with Bearer auth
- Deserialize response into typed structs

### Step 4 — Output formatting (`src/output.rs`)
- `--json` flag: raw JSON from API (default for piped output / LLM use)
- `--table` flag: human-readable table via `tabled`
- Auto-detect: JSON if stdout is not a TTY, table if it is

## Phase 2: Commands

### Step 5 — CLI structure (`src/main.rs`)
Top-level: `plausible [OPTIONS] <COMMAND>`

Global options:
- `--api-key <KEY>` — override config/env
- `--site-id <SITE>` — override config/env
- `--url <URL>` — override base URL
- `--json` — force JSON output
- `--table` — force table output

Running `plausible` with no args shows brief usage with examples:
```
Plausible Analytics CLI

Usage: plausible <COMMAND>

Commands:
  query      Query analytics data (visitors, pageviews, etc.)
  realtime   Get current realtime visitor count
  config     Show or set configuration

Run `plausible <command> --help` for detailed usage.

Examples:
  plausible query --metrics visitors,pageviews --date 7d
  plausible query --metrics visitors --dimension visit:country_name --date 30d
  plausible realtime
```

### Step 6 — `query` command (`src/commands/query.rs`)
Maps directly to `POST /api/v2/query`.

```
plausible query [OPTIONS]
```

Options:
- `--metrics <LIST>` — Comma-separated metrics (default: `visitors`)
- `--date <RANGE>` — Date range: `7d`, `30d`, `day`, `month`, `all`, or `2024-01-01,2024-07-01`
- `--dimension <DIM>` — Grouping dimension(s), repeatable
- `--filter <FILTER>` — Filter expressions, repeatable (e.g. `visit:country_name==Germany`)
- `--order-by <SPEC>` — Ordering (e.g. `visitors:desc`)
- `--limit <N>` — Result limit
- `--offset <N>` — Pagination offset

The `--help` for this command lists all available metrics and dimensions.

Filter syntax (CLI-friendly):
- `visit:country_name==Germany` → `["is", "visit:country_name", ["Germany"]]`
- `event:page!==/pricing` → `["is_not", "event:page", ["/pricing"]]`
- `event:page~=/blog` → `["contains", "event:page", ["/blog"]]`

### Step 7 — `realtime` command (`src/commands/realtime.rs`)
Simple wrapper: queries current visitors with appropriate date range.

```
plausible realtime
```

### Step 8 — `config` command (`src/commands/info.rs`)
```
plausible config          # show current config (redacted key)
plausible config set      # interactive or key=value config setup
```

## Phase 3: Polish

### Step 9 — Contextual help
- `plausible` (no args) → overview + examples
- `plausible query --help` → full options + list of metrics/dimensions
- `plausible query --help-metrics` → detailed metric descriptions
- `plausible query --help-dimensions` → detailed dimension descriptions

### Step 10 — Error handling
- Missing config → clear message with setup instructions
- API errors → show HTTP status + Plausible error message
- Network errors → suggest checking URL/connectivity

## Non-Goals (for now)
- Sites API (create/delete sites)
- Shared links API
- Goal management API
- Any TUI/interactive mode

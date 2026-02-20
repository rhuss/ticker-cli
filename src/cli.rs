use clap::Parser;
use std::str::FromStr;

use crate::model::TimeRange;

/// CLI stock ticker with Unicode braille charts.
///
/// Fetches stock price data and renders historical charts using Unicode
/// braille characters directly in the terminal.
#[derive(Parser, Debug)]
#[command(name = "tick", version, about)]
pub struct CliArgs {
    /// Stock ticker symbols (e.g., AAPL MSFT GOOG).
    /// Defaults to TICK_DEFAULT env var or IBM.
    #[arg(value_name = "TICKER")]
    pub tickers: Vec<String>,

    /// Time range for chart data.
    /// Valid: 1d, 5d, 1mo, 3mo, 6mo, 1y, 5y
    #[arg(short = 'r', long = "range", default_value = "1mo", value_parser = parse_range)]
    pub range: TimeRange,

    /// Output raw JSON instead of visual chart.
    #[arg(long)]
    pub json: bool,

    /// Anchor Y-axis at $0 for absolute price perspective.
    /// Ignored when --json is used.
    #[arg(long)]
    pub zero: bool,

    /// Disable colored output.
    #[arg(long = "no-color")]
    pub no_color: bool,
}

fn parse_range(s: &str) -> Result<TimeRange, String> {
    TimeRange::from_str(s)
}

impl CliArgs {
    /// Resolve the list of tickers, falling back to TICK_DEFAULT env or "IBM".
    pub fn resolve_tickers(&self) -> Vec<String> {
        if !self.tickers.is_empty() {
            return self.tickers.clone();
        }

        if let Ok(default) = std::env::var("TICK_DEFAULT") {
            if !default.is_empty() {
                return vec![default];
            }
        }

        vec!["IBM".to_string()]
    }
}

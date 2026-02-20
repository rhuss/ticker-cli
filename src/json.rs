use serde::Serialize;

use crate::model::{ChartSummary, PriceData, TimeRange};

/// JSON output for a single ticker.
#[derive(Serialize)]
pub struct JsonOutput {
    pub symbol: String,
    pub currency: String,
    pub range: String,
    pub current_price: f64,
    pub change_percent: f64,
    pub period_high: f64,
    pub period_low: f64,
    pub market_open: bool,
    pub data: Vec<JsonDataPoint>,
}

/// A single data point in JSON output.
#[derive(Serialize)]
pub struct JsonDataPoint {
    pub timestamp: i64,
    pub date: String,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: u64,
}

impl JsonOutput {
    /// Create JSON output from price data and summary.
    pub fn from_data(data: &PriceData, summary: &ChartSummary, range: TimeRange) -> Self {
        let data_points: Vec<JsonDataPoint> = data
            .data_points
            .iter()
            .filter(|p| p.close.is_some())
            .map(|p| {
                let date = format_date(p.timestamp, range);
                JsonDataPoint {
                    timestamp: p.timestamp,
                    date,
                    open: p.open.unwrap_or(0.0),
                    high: p.high.unwrap_or(0.0),
                    low: p.low.unwrap_or(0.0),
                    close: p.close.unwrap_or(0.0),
                    volume: p.volume.unwrap_or(0),
                }
            })
            .collect();

        Self {
            symbol: data.symbol.clone(),
            currency: data.currency.clone(),
            range: range.api_range().to_string(),
            current_price: summary.current_price,
            change_percent: summary.change_percent,
            period_high: summary.period_high,
            period_low: summary.period_low,
            market_open: summary.market_open,
            data: data_points,
        }
    }
}

/// Format timestamp as ISO date string.
fn format_date(ts: i64, range: TimeRange) -> String {
    let secs_per_day: i64 = 86400;
    let days = ts / secs_per_day;
    let (year, month, day) = days_to_ymd(days);

    if range.is_intraday() {
        let seconds_in_day = ((ts % secs_per_day) + secs_per_day) % secs_per_day;
        let hours = seconds_in_day / 3600;
        let minutes = (seconds_in_day % 3600) / 60;
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}",
            year, month, day, hours, minutes
        )
    } else {
        format!("{:04}-{:02}-{:02}", year, month, day)
    }
}

/// Convert days since epoch to (year, month, day).
fn days_to_ymd(days: i64) -> (i32, i32, i32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as i32, d as i32)
}

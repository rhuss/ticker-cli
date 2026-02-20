use serde::Deserialize;

use crate::model::{PriceData, PricePoint, TimeRange};

const BASE_URL: &str = "https://query2.finance.yahoo.com/v8/finance/chart";
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

/// Errors that can occur when fetching chart data.
#[derive(Debug)]
pub enum ApiError {
    Network(String),
    InvalidTicker(String),
    RateLimited,
    Parse(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Network(msg) => write!(f, "Network error: {}", msg),
            Self::InvalidTicker(sym) => write!(f, "Ticker '{}' not found", sym),
            Self::RateLimited => write!(f, "Rate limited. Please try again later."),
            Self::Parse(msg) => write!(f, "Failed to parse response: {}", msg),
        }
    }
}

impl ApiError {
    /// Return the appropriate exit code for this error.
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Network(_) | Self::RateLimited => 2,
            Self::InvalidTicker(_) | Self::Parse(_) => 3,
        }
    }
}

/// Fetch chart data from Yahoo Finance for the given symbol and range.
pub fn fetch_chart(symbol: &str, range: TimeRange) -> Result<PriceData, ApiError> {
    let url = format!(
        "{}/{}?range={}&interval={}",
        BASE_URL,
        symbol,
        range.api_range(),
        range.interval()
    );

    let response = ureq::get(&url)
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("429") {
                ApiError::RateLimited
            } else {
                ApiError::Network(msg)
            }
        })?;

    let body: String = response
        .into_body()
        .read_to_string()
        .map_err(|e| ApiError::Parse(e.to_string()))?;

    let chart_resp: ChartResponse =
        serde_json::from_str(&body).map_err(|e| ApiError::Parse(e.to_string()))?;

    if let Some(err) = chart_resp.chart.error {
        return Err(ApiError::InvalidTicker(format!(
            "{}: {}",
            err.code, err.description
        )));
    }

    let result = chart_resp
        .chart
        .result
        .and_then(|mut v| if v.is_empty() { None } else { Some(v.remove(0)) })
        .ok_or_else(|| ApiError::InvalidTicker(symbol.to_string()))?;

    let timestamps = result.timestamp.unwrap_or_default();
    let quote = result
        .indicators
        .quote
        .into_iter()
        .next()
        .unwrap_or_default();

    let data_points: Vec<PricePoint> = timestamps
        .iter()
        .enumerate()
        .filter_map(|(i, &ts)| {
            let open = quote.open.as_ref().and_then(|v| v.get(i).copied().flatten());
            let high = quote.high.as_ref().and_then(|v| v.get(i).copied().flatten());
            let low = quote.low.as_ref().and_then(|v| v.get(i).copied().flatten());
            let close = quote
                .close
                .as_ref()
                .and_then(|v| v.get(i).copied().flatten());
            let volume = quote
                .volume
                .as_ref()
                .and_then(|v| v.get(i).copied().flatten());

            // Skip data points where all OHLCV are null
            if open.is_none() && high.is_none() && low.is_none() && close.is_none() {
                return None;
            }

            Some(PricePoint {
                timestamp: ts,
                open,
                high,
                low,
                close,
                volume,
            })
        })
        .collect();

    Ok(PriceData {
        symbol: result.meta.symbol,
        currency: result.meta.currency.unwrap_or_else(|| "USD".to_string()),
        current_price: result.meta.regular_market_price.unwrap_or(0.0),
        previous_close: result.meta.previous_close.unwrap_or(0.0),
        regular_market_time: result.meta.regular_market_time.unwrap_or(0),
        data_points,
    })
}

// --- Serde response types for Yahoo Finance API ---

#[derive(Deserialize)]
struct ChartResponse {
    chart: ChartBody,
}

#[derive(Deserialize)]
struct ChartBody {
    result: Option<Vec<ChartResult>>,
    error: Option<ChartError>,
}

#[derive(Deserialize)]
struct ChartError {
    code: String,
    description: String,
}

#[derive(Deserialize)]
struct ChartResult {
    meta: Meta,
    timestamp: Option<Vec<i64>>,
    indicators: Indicators,
}

#[derive(Deserialize)]
struct Meta {
    symbol: String,
    currency: Option<String>,
    #[serde(rename = "regularMarketPrice")]
    regular_market_price: Option<f64>,
    #[serde(rename = "previousClose")]
    previous_close: Option<f64>,
    #[serde(rename = "regularMarketTime")]
    regular_market_time: Option<i64>,
}

#[derive(Deserialize)]
struct Indicators {
    quote: Vec<Quote>,
}

#[derive(Deserialize, Default)]
struct Quote {
    open: Option<Vec<Option<f64>>>,
    high: Option<Vec<Option<f64>>>,
    low: Option<Vec<Option<f64>>>,
    close: Option<Vec<Option<f64>>>,
    volume: Option<Vec<Option<u64>>>,
}

use std::fmt;
use std::str::FromStr;

/// Supported time ranges for chart data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeRange {
    Day1,
    Day5,
    Month1,
    Month3,
    Month6,
    Year1,
    Year5,
}

impl TimeRange {
    /// Returns the Yahoo Finance API interval parameter for this range.
    pub fn interval(&self) -> &'static str {
        match self {
            Self::Day1 => "5m",
            Self::Day5 => "15m",
            Self::Month1 => "1d",
            Self::Month3 => "1d",
            Self::Month6 => "1d",
            Self::Year1 => "1wk",
            Self::Year5 => "1wk",
        }
    }

    /// Returns the Yahoo Finance API range parameter value.
    pub fn api_range(&self) -> &'static str {
        match self {
            Self::Day1 => "1d",
            Self::Day5 => "5d",
            Self::Month1 => "1mo",
            Self::Month3 => "3mo",
            Self::Month6 => "6mo",
            Self::Year1 => "1y",
            Self::Year5 => "5y",
        }
    }

    /// Returns a human-readable label for display.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Day1 => "1D",
            Self::Day5 => "5D",
            Self::Month1 => "1M",
            Self::Month3 => "3M",
            Self::Month6 => "6M",
            Self::Year1 => "1Y",
            Self::Year5 => "5Y",
        }
    }

    /// Returns true if this is an intraday range.
    pub fn is_intraday(&self) -> bool {
        matches!(self, Self::Day1 | Self::Day5)
    }
}

impl fmt::Display for TimeRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.api_range())
    }
}

impl FromStr for TimeRange {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "1d" => Ok(Self::Day1),
            "5d" => Ok(Self::Day5),
            "1mo" => Ok(Self::Month1),
            "3mo" => Ok(Self::Month3),
            "6mo" => Ok(Self::Month6),
            "1y" => Ok(Self::Year1),
            "5y" => Ok(Self::Year5),
            _ => Err(format!(
                "invalid range '{}'. Valid options: 1d, 5d, 1mo, 3mo, 6mo, 1y, 5y",
                s
            )),
        }
    }
}

/// A single OHLCV data point.
#[derive(Debug, Clone)]
pub struct PricePoint {
    pub timestamp: i64,
    pub open: Option<f64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub close: Option<f64>,
    pub volume: Option<u64>,
}

/// Fetched price data for a single ticker.
#[derive(Debug, Clone)]
pub struct PriceData {
    pub symbol: String,
    pub currency: String,
    pub current_price: f64,
    pub previous_close: f64,
    pub regular_market_time: i64,
    pub data_points: Vec<PricePoint>,
}

/// Computed summary statistics for display.
#[derive(Debug, Clone)]
pub struct ChartSummary {
    pub ticker: String,
    pub current_price: f64,
    pub change_percent: f64,
    pub period_high: f64,
    pub period_low: f64,
    pub range_label: String,
    pub market_open: bool,
}

impl ChartSummary {
    /// Compute summary from price data and selected range.
    pub fn from_price_data(data: &PriceData, range: TimeRange) -> Self {
        let first_close = data
            .data_points
            .iter()
            .find_map(|p| p.close)
            .unwrap_or(data.current_price);

        let change_percent = if first_close != 0.0 {
            (data.current_price - first_close) / first_close * 100.0
        } else {
            0.0
        };

        let period_high = data
            .data_points
            .iter()
            .filter_map(|p| p.high)
            .fold(f64::NEG_INFINITY, f64::max);

        let period_low = data
            .data_points
            .iter()
            .filter_map(|p| p.low)
            .fold(f64::INFINITY, f64::min);

        // Simple market-open heuristic: check if the last update was recent
        // (within the last 5 minutes)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let market_open = (now - data.regular_market_time).abs() < 300;

        Self {
            ticker: data.symbol.clone(),
            current_price: data.current_price,
            change_percent,
            period_high: if period_high == f64::NEG_INFINITY {
                data.current_price
            } else {
                period_high
            },
            period_low: if period_low == f64::INFINITY {
                data.current_price
            } else {
                period_low
            },
            range_label: range.label().to_string(),
            market_open,
        }
    }
}

# Data Model: CLI Stock Ticker with Unicode Charts

**Date**: 2026-02-20
**Branch**: `001-cli-stock-ticker`

## Entities

### CliArgs

User-provided command-line arguments parsed at startup.

| Field | Type | Description | Validation |
|-------|------|-------------|------------|
| tickers | list of string | Stock ticker symbols (positional) | Default to `TICK_DEFAULT` env or "IBM" if empty |
| range | enum | Time range for chart data | Must be one of: 1d, 5d, 1mo, 3mo, 6mo, 1y, 5y. Default: 1mo |
| json | boolean | Output raw JSON instead of chart | Default: false |
| zero | boolean | Anchor Y-axis at $0 | Default: false. Ignored when json=true |
| no_color | boolean | Disable color output | Default: false |

### TimeRange

Enumeration of supported time ranges with their corresponding data intervals.

| Variant | Label | Data Interval | Typical Data Points |
|---------|-------|---------------|---------------------|
| 1d | 1 day | 5 minutes | ~78 |
| 5d | 5 days | 15 minutes | ~130 |
| 1mo | 1 month | 1 day | ~22 |
| 3mo | 3 months | 1 day | ~65 |
| 6mo | 6 months | 1 day | ~130 |
| 1y | 1 year | 1 week | ~52 |
| 5y | 5 years | 1 week | ~260 |

### PriceData

Fetched price data for a single ticker, deserialized from the API response.

| Field | Type | Description | Nullable |
|-------|------|-------------|----------|
| symbol | string | Ticker symbol (e.g., "AAPL") | No |
| currency | string | Currency code (e.g., "USD") | No |
| current_price | float | Most recent / real-time price | No |
| previous_close | float | Previous trading day close price | No |
| data_points | list of PricePoint | Historical OHLCV records | No (but may be empty) |

### PricePoint

A single OHLCV data point within a time series.

| Field | Type | Description | Nullable |
|-------|------|-------------|----------|
| timestamp | integer (unix) | Epoch seconds for this data point | No |
| open | float | Opening price | Yes (non-trading period) |
| high | float | Highest price in interval | Yes |
| low | float | Lowest price in interval | Yes |
| close | float | Closing price | Yes |
| volume | integer | Trading volume | Yes |

**Note**: Null values occur in Yahoo Finance responses for non-trading periods. The renderer skips null points when drawing the chart line.

### ChartSummary

Computed summary statistics displayed alongside the chart.

| Field | Type | Description | Derivation |
|-------|------|-------------|------------|
| ticker | string | Symbol being displayed | From PriceData.symbol |
| current_price | float | Current/last price | From PriceData.current_price |
| change_percent | float | % change over selected period | `(current - first_close) / first_close * 100` |
| period_high | float | Highest price in period | `max(data_points.*.high)` |
| period_low | float | Lowest price in period | `min(data_points.*.low)` |
| range_label | string | Human-readable range | From TimeRange variant label |
| market_open | boolean | Whether market is currently open | From API meta / market hours check |

### BrailleCanvas

Internal rendering buffer for the braille chart. Not exposed to users.

| Field | Type | Description |
|-------|------|-------------|
| cells | 2D array of u8 | Bitmask per braille character cell |
| width | integer | Number of character columns |
| height | integer | Number of character rows |
| pixel_width | integer | Effective horizontal pixels (width * 2) |
| pixel_height | integer | Effective vertical pixels (height * 4) |

## Entity Relationships

```
CliArgs ──parses──> TimeRange
  │
  └──fetches──> PriceData (one per ticker)
                   │
                   ├──contains──> PricePoint[] (time series)
                   │
                   └──derives──> ChartSummary
                                    │
                                    └──renders──> BrailleCanvas (visual mode)
                                                  or JSON output (json mode)
```

## State Transitions

This is a single-shot CLI tool with no persistent state. The data flow is strictly linear:

```
Parse Args → Fetch Data → Compute Summary → Render Output → Exit
```

For multiple tickers, the fetch/compute/render cycle repeats sequentially for each ticker.

# CLI Interface Contract: `tick`

**Date**: 2026-02-20

## Command Signature

```
tick [OPTIONS] [TICKERS]...
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `TICKERS` | positional, variadic | No | One or more stock ticker symbols (e.g., AAPL MSFT). Defaults to `TICK_DEFAULT` env var or "IBM". |

## Options

| Flag | Short | Type | Default | Description |
|------|-------|------|---------|-------------|
| `--range` | `-r` | string | `1mo` | Time range: 1d, 5d, 1mo, 3mo, 6mo, 1y, 5y |
| `--json` | | bool | false | Output raw JSON instead of visual chart |
| `--zero` | | bool | false | Anchor Y-axis at $0 (ignored with --json) |
| `--no-color` | | bool | false | Disable colored output |
| `--help` | `-h` | bool | | Show usage information |
| `--version` | `-V` | bool | | Show version |

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `TICK_DEFAULT` | Default ticker symbol when no positional args given | `IBM` |
| `NO_COLOR` | When set (any value), disables color output | unset |

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Invalid arguments (bad range, unknown flag) |
| 2 | Network error (no connection, timeout, rate limited) |
| 3 | Data error (invalid ticker, no data returned) |

## Visual Output Format

```
  {TICKER} {RANGE}  ${PRICE} ({CHANGE}%)  H:${HIGH}  L:${LOW}
  ${Y_MAX}┤
          │ [braille chart area]
  ${Y_MID}┤
          │ [braille chart area]
  ${Y_MIN}┤
          └─────────────────────────────
           {X_LABEL_1}  {X_LABEL_2}  {X_LABEL_3}
```

Header line: ticker, range label, current price, percentage change (green if positive, red if negative), period high, period low.

Chart area: Y-axis labels on the left, braille-dot line chart, X-axis date labels along the bottom.

When market is closed and range is 1d:
```
  Market closed. Showing last trading day ({DATE}).

  {normal chart output for last trading day}
```

## JSON Output Schema

When `--json` is used, the tool outputs a single JSON object to stdout (one object per ticker, separated by newlines for multiple tickers):

```json
{
  "symbol": "AAPL",
  "currency": "USD",
  "range": "1mo",
  "current_price": 182.52,
  "change_percent": 3.4,
  "period_high": 189.30,
  "period_low": 175.10,
  "market_open": true,
  "data": [
    {
      "timestamp": 1737504000,
      "date": "2026-01-22",
      "open": 176.50,
      "high": 178.20,
      "low": 175.10,
      "close": 177.80,
      "volume": 45000000
    }
  ]
}
```

Fields:
- `symbol`: Ticker symbol
- `currency`: Currency code from exchange
- `range`: Requested range
- `current_price`: Current or last traded price
- `change_percent`: Percentage change over the period
- `period_high`: Highest price in the period
- `period_low`: Lowest price in the period
- `market_open`: Whether the market is currently in regular trading hours
- `data`: Array of OHLCV data points with ISO date strings

Null OHLCV values (non-trading periods) are excluded from the `data` array.

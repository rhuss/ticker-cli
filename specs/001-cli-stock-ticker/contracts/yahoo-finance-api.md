# External API Contract: Yahoo Finance v8 Chart

**Date**: 2026-02-20

## Endpoint

```
GET https://query2.finance.yahoo.com/v8/finance/chart/{SYMBOL}
```

## Request

### Path Parameters

| Parameter | Type | Description |
|-----------|------|-------------|
| `SYMBOL` | string | Stock ticker symbol (e.g., AAPL, IBM, MSFT) |

### Query Parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `range` | string | Yes | One of: 1d, 5d, 1mo, 3mo, 6mo, 1y, 5y |
| `interval` | string | Yes | Data granularity: 5m, 15m, 1d, 1wk |
| `includeAdjustedClose` | boolean | No | Include adjusted close data. Default: true |

### Required Headers

| Header | Value | Notes |
|--------|-------|-------|
| `User-Agent` | Standard browser UA string | Requests without User-Agent are rejected |

### Range-to-Interval Mapping (used by `tick`)

| Range | Interval |
|-------|----------|
| 1d | 5m |
| 5d | 15m |
| 1mo | 1d |
| 3mo | 1d |
| 6mo | 1d |
| 1y | 1wk |
| 5y | 1wk |

## Response (200 OK)

### Key Paths

| Path | Type | Description |
|------|------|-------------|
| `chart.result[0].meta.symbol` | string | Ticker symbol |
| `chart.result[0].meta.currency` | string | Currency code |
| `chart.result[0].meta.regularMarketPrice` | float | Current/last price |
| `chart.result[0].meta.previousClose` | float | Previous close |
| `chart.result[0].meta.regularMarketTime` | integer | Last update (unix) |
| `chart.result[0].timestamp` | int[] | Array of unix timestamps |
| `chart.result[0].indicators.quote[0].open` | float?[] | Open prices (nullable) |
| `chart.result[0].indicators.quote[0].high` | float?[] | High prices (nullable) |
| `chart.result[0].indicators.quote[0].low` | float?[] | Low prices (nullable) |
| `chart.result[0].indicators.quote[0].close` | float?[] | Close prices (nullable) |
| `chart.result[0].indicators.quote[0].volume` | int?[] | Volumes (nullable) |

### Error Response

```json
{
  "chart": {
    "result": null,
    "error": {
      "code": "Not Found",
      "description": "No data found, symbol may be delisted"
    }
  }
}
```

## Rate Limits

- Soft limit: ~360 requests/hour per IP
- Hard response: HTTP 429 (Too Many Requests)
- No official documentation on exact limits
- Recommendation: add 200ms delay between requests when fetching multiple tickers

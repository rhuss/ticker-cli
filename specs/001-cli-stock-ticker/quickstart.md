# Quickstart: CLI Stock Ticker (`tick`)

**Date**: 2026-02-20
**Branch**: `001-cli-stock-ticker`

## Prerequisites

- Rust toolchain (1.70+ for `std::io::IsTerminal`)
- Internet connection
- Terminal with Unicode support

## Build

```bash
cargo build --release
```

The binary is produced at `target/release/tick`.

## Usage

```bash
# Default: show IBM chart for past month
tick

# Show a specific ticker
tick AAPL

# Show 1-year chart
tick AAPL -r 1y

# Multiple tickers
tick AAPL MSFT GOOG

# JSON output for scripting
tick AAPL --json

# Pipe JSON to jq
tick AAPL --json | jq '.current_price'

# Zero-baseline chart
tick AAPL --zero

# Override default ticker via env var
TICK_DEFAULT=MSFT tick

# Suppress color
tick AAPL --no-color
NO_COLOR=1 tick AAPL
```

## Supported Time Ranges

| Flag | Period |
|------|--------|
| `-r 1d` | 1 day (intraday, 5-min intervals) |
| `-r 5d` | 5 days (15-min intervals) |
| `-r 1mo` | 1 month (daily, default) |
| `-r 3mo` | 3 months (daily) |
| `-r 6mo` | 6 months (daily) |
| `-r 1y` | 1 year (weekly) |
| `-r 5y` | 5 years (weekly) |

## Expected Output

```
  AAPL 1mo  $182.52 (+3.4%)  H:$189.30  L:$175.10
  $189┤
      │            ⣠⠤⠒⠒⠢⡀
      │        ⢀⠔⠁        ⠈⠢⡀
  $182┤    ⡠⠊⠁              ⠈⠢⡀
      │⡠⠔⠁                    ⠑⢄
  $175┤⠁                        ⠈⠢
      └──────────────────────────────
       Jan 22    Feb 01    Feb 12
```

## Project Structure

```
src/
├── main.rs          # Entry point, CLI parsing
├── api.rs           # Yahoo Finance HTTP client
├── model.rs         # Data types (PriceData, PricePoint, ChartSummary)
├── chart.rs         # Braille canvas and line rendering
├── render.rs        # Output formatting (chart + summary + axes)
└── json.rs          # JSON output mode

tests/
├── api_test.rs      # Response parsing tests (with fixtures)
├── chart_test.rs    # Braille rendering unit tests
├── render_test.rs   # Output formatting tests
└── cli_test.rs      # Argument parsing tests
```

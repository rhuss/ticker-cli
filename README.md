# tick - CLI Stock Ticker

> Smoke test project for [Specification-Driven Development (SDD)](https://github.com/rhuss/specify) workflow.

A terminal-based stock ticker tool that renders historical price charts using Unicode braille characters. Get a quick visual of any stock's price history without leaving your terminal.

![tick showing IBM 1-month price chart with braille rendering](docs/screenshot.png)

## Features

- **Unicode Braille Charts**: Renders price history as line charts using braille characters (U+2800-U+28FF) for high-resolution terminal graphics
- **Multiple Time Ranges**: View price data across 7 time periods: `1d`, `5d`, `1mo` (default), `3mo`, `6mo`, `1y`, `5y`
- **Multiple Tickers**: Pass multiple symbols to view charts sequentially (`tick AAPL MSFT GOOG`)
- **JSON Output**: Machine-readable output via `--json` for scripting and pipeline integration
- **Adaptive Display**: Charts auto-scale to terminal width for optimal resolution
- **Color Support**: Green/red price change coloring with full `NO_COLOR` and non-TTY detection
- **Zero Baseline**: Optional `--zero` flag to anchor the Y-axis at $0 for absolute perspective
- **Default Ticker**: Defaults to IBM, configurable via `TICK_DEFAULT` environment variable
- **Zero Configuration**: Works out of the box with no API keys or accounts required

## Usage

```bash
# Default ticker (IBM)
tick

# Specific stock
tick AAPL

# One-year chart
tick AAPL -r 1y

# Multiple tickers
tick AAPL MSFT GOOG

# JSON output for scripting
tick AAPL --json | jq '.current_price'

# Zero-baseline chart
tick AAPL --zero

# No color output
tick AAPL --no-color
```

## Installation

```bash
cargo install --path .
```

## About SDD

This project was built as a smoke test for the [SDD](https://github.com/rhuss/cc-sdd) (Specification-Driven Development) Claude Code plugin. SDD is a methodology where a detailed specification is written first, then a plan with tasks is derived from it, and finally the implementation follows the spec precisely. Every feature in this tool traces back to a formal requirement in the specification.

> [!NOTE]
> The [cc-sdd](https://github.com/rhuss/cc-sdd) plugin is unmaintained and served as an experimental prototype for exploring specification-driven development workflows with Claude Code.

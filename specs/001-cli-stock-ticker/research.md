# Research: CLI Stock Ticker with Unicode Charts

**Date**: 2026-02-20
**Branch**: `001-cli-stock-ticker`

## Decision 1: Data Source API

**Decision**: Yahoo Finance v8 chart endpoint (raw HTTP via `ureq`)

**Rationale**: The `/v8/finance/chart/{SYMBOL}` endpoint provides historical OHLCV data and current price metadata in a single request without requiring an API key or authentication. The `range` parameter accepts exactly the values our spec requires (1d, 5d, 1mo, 3mo, 6mo, 1y, 5y). The `meta.regularMarketPrice` field gives us the current price without a separate request.

**Alternatives considered**:
- `yahoo_finance_api` crate (v4.1.0): Wraps the same endpoint with typed responses and cookie/crumb handling. Rejected because it pulls in `tokio` or requires the `blocking` feature flag, and the v8 chart endpoint rarely needs crumb auth. Adds dependency weight for minimal benefit on a single-endpoint tool.
- Alpha Vantage: Requires API key registration, 25 req/day free tier limit. Rejected for violating SC-005 (no API key required).
- Twelve Data: Requires API key. Same rejection as Alpha Vantage.

**Key details**:
- Endpoint: `https://query2.finance.yahoo.com/v8/finance/chart/{SYMBOL}?range={RANGE}&interval={INTERVAL}`
- Requires `User-Agent` header (standard browser string)
- Response paths: timestamps at `chart.result[0].timestamp`, OHLCV at `chart.result[0].indicators.quote[0].*`, current price at `chart.result[0].meta.regularMarketPrice`
- Rate limit: ~360 requests/hour (soft), HTTP 429 on throttle
- Null values possible in OHLCV arrays for non-trading periods

**Interval mapping per range**:

| Range | Interval | Rationale |
|-------|----------|-----------|
| 1d    | 5m       | ~78 data points for a trading day |
| 5d    | 15m      | ~130 data points |
| 1mo   | 1d       | ~22 data points |
| 3mo   | 1d       | ~65 data points |
| 6mo   | 1d       | ~130 data points |
| 1y    | 1wk      | ~52 data points |
| 5y    | 1wk      | ~260 data points |

## Decision 2: HTTP Client

**Decision**: `ureq` v3 (blocking HTTP client)

**Rationale**: Single-shot CLI making 1-3 sequential HTTP requests does not benefit from async. `ureq` compiles fast, produces a smaller binary, and has a simpler API than `reqwest`. No need for `tokio` runtime overhead.

**Alternatives considered**:
- `reqwest` (async): Full-featured but requires `tokio` runtime. Overkill for blocking sequential requests.
- `reqwest` with `blocking` feature: Still pulls in `tokio` as a dependency. Larger binary.

## Decision 3: CLI Argument Parsing

**Decision**: `clap` v4 with derive macros

**Rationale**: Industry standard for Rust CLIs. Derive macros provide a clean, type-safe interface. Built-in `--help`, `--version`, argument validation, and error messages. Maps directly to FR-016 and FR-017.

**Alternatives considered**:
- `argh`: Lighter but less ecosystem support and fewer features.
- Manual parsing with `std::env::args`: No benefit for the flag complexity in this spec.

## Decision 4: Color Output

**Decision**: `colored` v3

**Rationale**: Simple API (`"text".green()`, `"text".red()`). Respects `NO_COLOR` environment variable out of the box. Lightweight. Satisfies FR-011 and FR-012.

**Alternatives considered**:
- `termcolor`: More control over buffered output but more verbose API for simple green/red coloring.
- `crossterm`: Full terminal control library. Overkill for color-only output.
- `ansi_term`: Unmaintained.

## Decision 5: Terminal Width Detection

**Decision**: `terminal_size` v0.4

**Rationale**: Cross-platform, minimal dependency. Returns terminal dimensions as a simple struct. Combined with `std::io::IsTerminal` (Rust 1.70+ stdlib), covers FR-010 and FR-012 TTY detection without additional crates.

**Alternatives considered**:
- `crossterm::terminal::size()`: Pulls in the full crossterm crate for one function.
- Manual ioctl calls: Not cross-platform.

## Decision 6: Braille Chart Rendering

**Decision**: Implement from scratch (~50 lines)

**Rationale**: The braille encoding is pure bit manipulation. Each character is `U+2800 + bitmask` where the bitmask represents which of 8 dots are raised in a 2x4 grid. A canvas is just a 2D array of `u8` values. Setting a pixel is one bitwise OR. Rendering is one `char::from_u32` per cell. Bresenham's line algorithm connects data points. Total implementation is approximately 50 lines with zero dependencies.

**Alternatives considered**:
- `drawille` (v0.3.0): Uses `HashMap` internally for pixel storage. Overkill for a fixed-size canvas.
- `textplots` (v0.8.7): Full plotting library with its own axis/label rendering. Too opinionated for our custom layout.
- `braillefb`: Framebuffer abstraction. Adds unnecessary indirection.

**Braille pixel map (canonical)**:
```
pixel_map[row][col] = [
    [0x01, 0x08],  // row 0 (top)
    [0x02, 0x10],  // row 1
    [0x04, 0x20],  // row 2
    [0x40, 0x80],  // row 3 (bottom)
]
```

Resolution: `2 * chart_width` pixels horizontal, `4 * chart_height` pixels vertical.

## Decision 7: JSON Serialization

**Decision**: `serde` v1 + `serde_json` v1

**Rationale**: Universal standard for Rust JSON serialization. Derive macros for zero-boilerplate. Satisfies FR-009.

**No alternatives considered**: There is no credible alternative in the Rust ecosystem for structured JSON output.

## Final Dependency Summary

| Crate | Version | Purpose |
|-------|---------|---------|
| `clap` | 4 (derive) | CLI argument parsing, help, version |
| `ureq` | 3 | Blocking HTTP client |
| `serde` | 1 (derive) | Deserialization |
| `serde_json` | 1 | JSON parsing and output |
| `colored` | 3 | Terminal color output |
| `terminal_size` | 0.4 | Terminal dimension detection |

**From stdlib (no crate)**:
- `std::io::IsTerminal` for TTY detection
- `char::from_u32` for braille character encoding
- `std::process::exit` for exit codes

**Total**: 6 direct dependencies, no async runtime, no TUI framework.

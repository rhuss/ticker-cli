# Feature Specification: CLI Stock Ticker with Unicode Charts

**Feature Branch**: `001-cli-stock-ticker`
**Created**: 2026-02-20
**Status**: Draft
**Input**: User description: "CLI stock ticker tool with historical charts in unicode"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Quick Stock Price Lookup (Priority: P1)

A user wants to quickly check the current price and recent trend of a stock without leaving the terminal. They type a short command with a ticker symbol and immediately see a visual price chart with key summary data, then the tool exits.

**Why this priority**: This is the core value proposition. A single command that gives you a clear visual of a stock's price history is the reason the tool exists.

**Independent Test**: Can be fully tested by running `tick AAPL` and verifying that a braille-dot chart renders in the terminal alongside current price, percentage change, and period high/low values.

**Acceptance Scenarios**:

1. **Given** a user has the tool installed and an internet connection, **When** they run `tick AAPL`, **Then** they see a braille-dot line chart of AAPL's price over the default period (1mo), a header showing the ticker name, current price, and percentage change, and the period high/low values.
2. **Given** a user runs `tick` with no arguments, **When** the tool executes, **Then** it displays the chart for the default ticker (IBM), configurable via the `TICK_DEFAULT` environment variable.
3. **Given** a user runs `tick AAPL MSFT GOOG`, **When** the tool executes, **Then** it displays charts for each ticker sequentially, one after another.

---

### User Story 2 - Historical Range Selection (Priority: P2)

A user wants to view a stock's price history over different time periods, from intraday to multi-year, to understand short-term movements or long-term trends.

**Why this priority**: Flexible time ranges transform the tool from a simple price checker into a useful analysis tool. Without this, users are locked to a single view.

**Independent Test**: Can be fully tested by running `tick AAPL -r 1y` and verifying the chart covers one year of data with appropriate axis labels.

**Acceptance Scenarios**:

1. **Given** a user wants to see a 1-year chart, **When** they run `tick AAPL -r 1y`, **Then** the chart displays 1 year of price data with monthly axis labels.
2. **Given** a user requests an intraday chart on a weekend, **When** they run `tick AAPL -r 1d`, **Then** the tool displays a "Market closed" message followed by the most recent trading day's intraday data.
3. **Given** a user specifies an invalid range like `-r 2w`, **When** the tool executes, **Then** it shows a clear error message listing the valid range options.

---

### User Story 3 - Machine-Readable Output (Priority: P3)

A user wants to integrate stock data into scripts or pipelines by getting raw price data in a structured format instead of a visual chart.

**Why this priority**: JSON output enables composability with other tools, turning `tick` from a visual-only tool into a data source for automation.

**Independent Test**: Can be fully tested by running `tick AAPL --json` and verifying the output is valid JSON containing the price data series plus summary fields.

**Acceptance Scenarios**:

1. **Given** a user wants raw data, **When** they run `tick AAPL --json`, **Then** the tool outputs valid JSON containing the price data points (date, open, high, low, close, volume) and summary fields (current price, change percentage, period high, period low).
2. **Given** a user pipes JSON output to another tool, **When** they run `tick AAPL --json | jq '.current_price'`, **Then** the output contains only the current price value with no visual chart or decorations.

---

### User Story 4 - Color and Display Adaptation (Priority: P4)

A user expects the chart to look good in their terminal regardless of width, and to respect their color preferences and piping context.

**Why this priority**: Terminal compatibility ensures the tool works reliably across environments. Without adaptive rendering, the chart may look broken in narrow terminals or produce garbage when piped.

**Independent Test**: Can be fully tested by resizing the terminal and running `tick AAPL` at different widths, verifying the chart adapts, and by piping `tick AAPL | cat` to verify color codes are suppressed.

**Acceptance Scenarios**:

1. **Given** a user has a 120-column terminal, **When** they run `tick AAPL`, **Then** the chart fills the available width for maximum resolution.
2. **Given** a user has `NO_COLOR` set in their environment, **When** they run `tick AAPL`, **Then** the output contains no ANSI color codes.
3. **Given** a user pipes the output, **When** they run `tick AAPL | cat`, **Then** the output contains no ANSI color codes (auto-detected non-TTY).

---

### Edge Cases

- What happens when the user provides an invalid or non-existent ticker symbol? The tool displays a clear error message indicating the ticker was not found.
- What happens when there is no internet connection? The tool displays a network error message and exits with a non-zero exit code.
- What happens when the data source is temporarily unavailable or rate-limited? The tool displays an appropriate error message suggesting the user retry.
- What happens when the terminal is extremely narrow (fewer than 40 columns)? The tool renders a minimal chart or displays a message that the terminal is too narrow.
- What happens when the user requests a zero-baseline chart for a high-priced stock? The chart renders with Y-axis starting at $0, compressing the price line toward the top of the chart.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The tool MUST accept one or more stock ticker symbols as positional arguments.
- **FR-002**: The tool MUST default to ticker symbol IBM when no ticker argument is provided.
- **FR-003**: The tool MUST allow the default ticker to be overridden via the `TICK_DEFAULT` environment variable.
- **FR-004**: The tool MUST render a line chart using Unicode braille characters (U+2800 to U+28FF) to display price history.
- **FR-005**: The tool MUST support the following time range options via `-r` or `--range` flag: 1d (1 day), 5d (5 days), 1mo (1 month, default), 3mo (3 months), 6mo (6 months), 1y (1 year), 5y (5 years).
- **FR-006**: The tool MUST display summary data alongside the chart: ticker symbol, current price, percentage change over the selected period, and period high/low prices.
- **FR-007**: The tool MUST auto-scale the Y-axis to fit the data range of the selected period with reasonable padding.
- **FR-008**: The tool MUST support a `--zero` flag that anchors the Y-axis at $0 for absolute price perspective. This flag only affects visual chart rendering and is ignored when `--json` is used.
- **FR-009**: The tool MUST support a `--json` flag that outputs raw price data as valid JSON instead of a visual chart.
- **FR-010**: The tool MUST adapt the chart width to the current terminal width.
- **FR-011**: The tool MUST color the price change as green when the percentage change over the selected period is positive and red when negative, when outputting to an interactive terminal.
- **FR-012**: The tool MUST suppress color output when the `NO_COLOR` environment variable is set, when stdout is not a TTY, or when `--no-color` is passed.
- **FR-013**: When displaying intraday data and the market is closed, the tool MUST print a "Market closed" notice and display the most recent trading day's data.
- **FR-014**: The tool MUST exit with a zero exit code on success and a non-zero exit code on any error.
- **FR-015**: When multiple tickers are provided, the tool MUST display each ticker's chart sequentially in the order given.
- **FR-016**: The tool MUST display usage information when invoked with `-h` or `--help`, listing all available flags, arguments, and supported range values.
- **FR-017**: The tool MUST display its version when invoked with `-V` or `--version`.

### Key Entities

- **Ticker**: A stock symbol identifying a publicly traded company (e.g., AAPL, IBM, MSFT). Used as the primary lookup key for price data.
- **Price Data Point**: A single data record containing date/time, open, high, low, close, and volume values for a given period interval.
- **Chart**: A Unicode braille-dot rendering of a price data series, scaled to fit the terminal dimensions, with labeled axes.
- **Summary**: A compact display of current price, percentage change, and period high/low derived from the fetched price data.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can retrieve and view a stock chart within 3 seconds of running the command (including network fetch time under normal conditions).
- **SC-002**: The braille chart renders correctly in any terminal emulator that supports Unicode, at any terminal width of 40 columns or greater.
- **SC-003**: The chart provides a minimum vertical resolution of 8 distinct price levels per terminal row (via braille 4-dot height), allowing users to distinguish price movements of 1% or more of the displayed range.
- **SC-004**: The JSON output mode produces valid, parseable JSON that can be consumed by standard tools like `jq` without errors.
- **SC-005**: The tool works without requiring any API keys, accounts, or configuration for basic usage.
- **SC-006**: Color output respects the `NO_COLOR` convention and TTY detection with zero manual configuration required.

## Assumptions

- Users have a terminal emulator that supports Unicode braille characters (most modern terminals do).
- Users have an active internet connection when running the tool.
- The tool only supports equity/stock tickers traded on major exchanges. Crypto, forex, and OTC securities are out of scope.
- Free data sources may have rate limits; the tool does not implement local caching in this version.
- The default time range of 1 month provides a useful balance between recency and trend visibility.
- Chart height is determined by terminal height or a reasonable default (not user-configurable in this version).

## Out of Scope

- Live/streaming real-time updates or auto-refresh
- TUI dashboard mode for monitoring multiple stocks simultaneously
- Technical indicators (RSI, MACD, moving averages, Bollinger bands)
- Portfolio tracking or watchlist management
- Crypto, forex, or commodity support
- Local data caching or offline mode
- User accounts or authentication
- Candlestick or OHLC chart styles (line chart only)

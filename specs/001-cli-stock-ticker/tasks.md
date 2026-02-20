# Tasks: CLI Stock Ticker with Unicode Charts

**Input**: Design documents from `/specs/001-cli-stock-ticker/`
**Prerequisites**: plan.md (required), spec.md (required), research.md, data-model.md, contracts/

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and dependency configuration

- [x] T001 (tmp-blc.1) Create Rust project with `cargo init --name tick` and configure Cargo.toml with all 6 dependencies (clap 4 with derive, ureq 3, serde 1 with derive, serde_json 1, colored 3, terminal_size 0.4), set edition = "2021", and add release profile (opt-level = "z", lto = true, codegen-units = 1, strip = true) per research.md dependency summary

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core data types and rendering engine that all user stories depend on

- [x] T002 (tmp-61x.1) Define core data types in src/model.rs: TimeRange enum (variants Day1, Day5, Month1, Month3, Month6, Year1, Year5) with Display impl, FromStr/clap ValueEnum parsing (accepting "1d", "5d", "1mo", "3mo", "6mo", "1y", "5y"), interval() method returning the Yahoo Finance interval string, and label() method for display; PricePoint struct (timestamp: i64, open/high/low/close: Option<f64>, volume: Option<u64>); PriceData struct (symbol, currency, current_price, previous_close: f64, data_points: Vec<PricePoint>); ChartSummary struct per data-model.md
- [x] T003 (tmp-61x.2) [P] Define CLI argument struct (CliArgs) in src/cli.rs using clap derive macros with: tickers as optional variadic positional args, --range/-r with TimeRange type defaulting to Month1, --json bool flag, --zero bool flag, --no-color bool flag, and resolve_tickers() method that falls back to TICK_DEFAULT env var then "IBM" per FR-001/FR-002/FR-003 and contracts/cli-interface.md
- [x] T004 (tmp-61x.3) [P] Implement BrailleCanvas in src/chart.rs: struct with cells (Vec<Vec<u8>>), width/height fields; new(width, height) constructor; PIXEL_MAP constant [[0x01,0x08],[0x02,0x10],[0x04,0x20],[0x40,0x80]]; set_pixel(px, py) method using canvas[py/4][px/2] |= PIXEL_MAP[py%4][px%2]; draw_line(x0, y0, x1, y1) method using Bresenham's algorithm per research.md; render() method returning Vec<String> where each cell becomes char::from_u32(0x2800 + bits)

**Checkpoint**: Foundation ready, all data types and rendering primitives available

---

## Phase 3: User Story 1 - Quick Stock Price Lookup (Priority: P1) MVP

**Goal**: User runs `tick AAPL` and sees a braille-dot line chart with price summary for the default 1-month period

**Independent Test**: Run `tick AAPL` and verify braille chart renders with current price, change %, and period high/low

### Implementation for User Story 1

- [x] T005 (tmp-5q2.1) [US1] Implement Yahoo Finance API client in src/api.rs: fetch_chart(symbol, range) function that builds URL per contracts/yahoo-finance-api.md (https://query2.finance.yahoo.com/v8/finance/chart/{SYMBOL}?range={range}&interval={interval}), sets User-Agent header, makes GET request with ureq, deserializes response JSON into intermediate serde structs matching the API response shape (ChartResponse, ChartResult, Meta, Indicators, Quote), converts to PriceData filtering out null OHLCV values, and returns Result<PriceData> with typed errors (NetworkError, InvalidTicker, RateLimited, ParseError) per exit codes in contracts/cli-interface.md
- [x] T006 (tmp-5q2.2) [US1] Implement ChartSummary::from_price_data(data, range) in src/model.rs: compute change_percent as (current_price - first_valid_close) / first_valid_close * 100, period_high as max of non-null highs, period_low as min of non-null lows, set range_label from TimeRange::label(), determine market_open from API meta regularMarketTime
- [x] T007 (tmp-5q2.3) [US1] Implement visual output renderer in src/render.rs: render_chart(data, summary, chart_width, chart_height, use_color, zero_baseline) function that (1) prints header line "{TICKER} {RANGE}  ${PRICE} ({CHANGE}%)  H:${HIGH}  L:${LOW}" per contracts/cli-interface.md visual format, (2) maps close prices to braille pixel coordinates using Y-axis auto-scaling with 5% padding per data-model.md BrailleCanvas specs (or zero-baseline if flag set), (3) draws lines between consecutive non-null data points on BrailleCanvas, (4) renders Y-axis labels (min, mid, max prices) on left side with box-drawing chars, (5) renders X-axis date labels along bottom, (6) detects terminal width via terminal_size crate and defaults to 80 if unavailable
- [x] T008 (tmp-5q2.4) [US1] Wire up main.rs entry point: parse CliArgs, resolve tickers via resolve_tickers(), loop over each ticker calling api::fetch_chart() then model::ChartSummary::from_price_data() then render::render_chart(), handle errors by printing to stderr and setting appropriate exit code (1 for arg errors, 2 for network, 3 for data errors) per FR-014, add 200ms delay between multiple ticker fetches per Yahoo Finance rate limit guidance

**Checkpoint**: `tick AAPL` produces a braille chart with summary. MVP functional.

---

## Phase 4: User Story 2 - Historical Range Selection (Priority: P2)

**Goal**: User runs `tick AAPL -r 1y` and sees a chart covering the requested period with appropriate axis labels

**Independent Test**: Run `tick AAPL -r 1y` and verify 1-year chart with monthly X-axis labels; run `tick AAPL -r 1d` on weekend and verify "Market closed" message

### Implementation for User Story 2

- [x] T009 (tmp-czm.1) [US2] Implement range-aware X-axis label generation in src/render.rs: format_x_labels(timestamps, range, chart_width) function that selects appropriate date format per range (1d: "HH:MM", 5d: "Mon HH:MM", 1mo/3mo: "Mon DD", 6mo/1y: "Mon", 5y: "YYYY"), distributes 3-5 evenly spaced labels across the chart width, uses chrono-free timestamp formatting via manual epoch-to-date conversion or simple division-based label placement
- [x] T010 (tmp-czm.2) [US2] Implement market-closed detection in src/api.rs: add is_market_open(meta) helper that checks regularMarketTime against current time and trading hours (NYSE: Mon-Fri 9:30-16:00 ET), when range is 1d and market is closed print "Market closed. Showing last trading day ({DATE})." before the chart per FR-013
- [x] T011 (tmp-czm.3) [US2] Implement --zero flag in src/render.rs: when zero_baseline is true, set Y-axis minimum to 0.0 instead of data minimum, adjust scaling formula so py = round((y_max - value) / y_max * (pixel_height - 1)), update Y-axis labels to start from $0 per FR-008

**Checkpoint**: All 7 time ranges produce correctly labeled charts. Market-closed notice works for intraday.

---

## Phase 5: User Story 3 - Machine-Readable Output (Priority: P3)

**Goal**: User runs `tick AAPL --json` and gets valid JSON with price data for scripting

**Independent Test**: Run `tick AAPL --json | jq '.current_price'` and verify valid JSON output

### Implementation for User Story 3

- [x] T012 (tmp-pi9.1) [P] [US3] Define JSON output structs in src/json.rs: JsonOutput struct with fields (symbol, currency, range, current_price, change_percent, period_high, period_low, market_open, data: Vec<JsonDataPoint>) all with #[derive(Serialize)]; JsonDataPoint struct with (timestamp: i64, date: String, open/high/low/close: f64, volume: u64); impl From<(&PriceData, &ChartSummary)> for JsonOutput that filters null data points and formats timestamps as ISO date strings ("YYYY-MM-DD" or "YYYY-MM-DD HH:MM" for intraday) per contracts/cli-interface.md JSON schema
- [x] T013 (tmp-pi9.2) [US3] Wire --json flag in src/main.rs: when args.json is true, skip render::render_chart() and instead convert PriceData + ChartSummary to JsonOutput, serialize with serde_json::to_string_pretty(), print to stdout; for multiple tickers print one JSON object per line (newline-delimited JSON) per contracts/cli-interface.md

**Checkpoint**: `tick AAPL --json | jq '.'` produces valid, parseable JSON.

---

## Phase 6: User Story 4 - Color and Display Adaptation (Priority: P4)

**Goal**: Chart adapts to terminal width and respects color preferences (NO_COLOR, pipe, --no-color)

**Independent Test**: Resize terminal and verify chart adapts; run `tick AAPL | cat` and verify no ANSI codes; set NO_COLOR=1 and verify monochrome output

### Implementation for User Story 4

- [x] T014 (tmp-8h0.1) [US4] Implement color control in src/render.rs: determine use_color by checking (1) --no-color flag is not set AND (2) NO_COLOR env var is not set AND (3) stdout IsTerminal, pass use_color to render functions, apply green/red coloring to change_percent and price in header line using colored crate (which auto-respects NO_COLOR), when use_color is false call colored::control::set_override(false) per FR-011/FR-012
- [x] T015 (tmp-8h0.2) [US4] Handle terminal width edge cases in src/render.rs: when terminal_size returns None (piped/redirected) default to 80 columns, when terminal width < 40 print error "Terminal too narrow (minimum 40 columns required)" to stderr and exit with code 1, subtract Y-axis label width (8 chars) from available width to compute chart_width per FR-010 and edge cases in spec.md

**Checkpoint**: Color, width adaptation, and edge cases all handled correctly.

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Testing, validation, and cleanup

- [x] T016 (tmp-9wv.1) [P] Create API response test fixtures in tests/fixtures/: capture real responses for aapl_1mo.json (normal 1mo data), ibm_1d.json (intraday data), invalid.json (error response for bad ticker), and empty.json (ticker with no data) by running actual API queries and saving response bodies
- [x] T017 (tmp-9wv.2) [P] Add unit tests for BrailleCanvas in tests/chart_test.rs: test set_pixel at all 8 dot positions in a cell, test draw_line horizontal/vertical/diagonal, test render produces correct Unicode braille characters, test canvas dimensions match pixel resolution (2*width x 4*height)
- [x] T018 (tmp-9wv.3) [P] Add unit tests for API response parsing in tests/api_test.rs: test deserialization of fixture files into PriceData, test null value filtering, test error response handling, test invalid JSON handling
- [x] T019 (tmp-9wv.4) [P] Add unit tests for CLI argument parsing in tests/cli_test.rs: test default ticker (IBM), test TICK_DEFAULT env var override, test valid range values, test invalid range error, test --json and --zero flags, test --help and --version
- [x] T020 (tmp-9wv.5) Run quickstart.md scenarios end-to-end: verify `tick`, `tick AAPL`, `tick AAPL -r 1y`, `tick AAPL --json`, `tick AAPL --zero`, `tick AAPL --no-color`, and `tick AAPL MSFT` all produce expected output per quickstart.md

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies, start immediately
- **Foundational (Phase 2)**: Depends on Phase 1 completion, BLOCKS all user stories
- **User Story 1 (Phase 3)**: Depends on Phase 2 completion, this is the MVP
- **User Story 2 (Phase 4)**: Depends on Phase 3 (builds on render.rs and api.rs from US1)
- **User Story 3 (Phase 5)**: Depends on Phase 3 (needs PriceData and ChartSummary from US1)
- **User Story 4 (Phase 6)**: Depends on Phase 3 (refines render.rs from US1)
- **Polish (Phase 7)**: Depends on all user story phases

### User Story Dependencies

- **US1 (P1)**: Core MVP. Implements fetch, compute, and render. All other stories build on this.
- **US2 (P2)**: Extends US1's render.rs with range-aware labels and api.rs with market-closed logic.
- **US3 (P3)**: Can start after US1. Adds json.rs module and --json branch in main.rs. Independent of US2.
- **US4 (P4)**: Can start after US1. Refines render.rs color/width logic. Independent of US2/US3.

Note: US3 and US4 can run in parallel after US1 is complete, since US3 touches json.rs/main.rs and US4 touches render.rs.

### Within Each User Story

- Data types/models before API/service code
- API/service code before rendering/output
- Rendering before main.rs wiring

### Parallel Opportunities

- Phase 2: T003 (cli.rs) and T004 (chart.rs) can run in parallel (both depend only on T002 model.rs)
- Phase 5 + Phase 6: US3 and US4 can run in parallel after US1 completion (different files)
- Phase 7: All test fixture and test tasks (T016-T019) can run in parallel

---

## Parallel Example: After US1 Completion

```bash
# US3 and US4 can proceed in parallel since they touch different files:
Task: "[US3] Define JSON output structs in src/json.rs"       # US3 developer
Task: "[US4] Implement color control in src/render.rs"         # US4 developer
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup (T001)
2. Complete Phase 2: Foundational (T002-T004)
3. Complete Phase 3: User Story 1 (T005-T008)
4. **STOP and VALIDATE**: Run `tick AAPL` and verify chart renders
5. Working tool with basic chart for any ticker

### Incremental Delivery

1. Setup + Foundational -> Foundation ready
2. Add US1 -> `tick AAPL` works (MVP!)
3. Add US2 -> All time ranges with proper labels
4. Add US3 -> `tick AAPL --json` for scripting
5. Add US4 -> Color control and terminal adaptation
6. Polish -> Tests and end-to-end validation

---

## Task Summary

| Phase | Tasks | Parallel |
|-------|-------|----------|
| Setup | 1 (T001) | - |
| Foundational | 3 (T002-T004) | T003, T004 |
| US1 (MVP) | 4 (T005-T008) | - |
| US2 | 3 (T009-T011) | - |
| US3 | 2 (T012-T013) | T012 |
| US4 | 2 (T014-T015) | - |
| Polish | 5 (T016-T020) | T016-T019 |
| **Total** | **20** | |

## Notes

- [P] tasks = different files, no dependencies
- [Story] label maps task to specific user story for traceability
- Each user story is independently testable after US1 foundation
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently

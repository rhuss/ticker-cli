# Implementation Plan: CLI Stock Ticker with Unicode Charts

**Branch**: `001-cli-stock-ticker` | **Date**: 2026-02-20 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `/specs/001-cli-stock-ticker/spec.md`

## Summary

Build `tick`, a single-shot Rust CLI tool that fetches stock price data from Yahoo Finance and renders historical price charts using Unicode braille characters in the terminal. The tool accepts ticker symbols as arguments, supports 7 time ranges (1d through 5y), adapts to terminal width, colors gains/losses, and offers a JSON output mode for scripting. Six direct dependencies, no async runtime, hand-rolled braille renderer.

## Technical Context

**Language/Version**: Rust (edition 2021, MSRV 1.70 for `std::io::IsTerminal`)
**Primary Dependencies**: clap 4 (CLI), ureq 3 (HTTP), serde/serde_json 1 (JSON), colored 3 (color), terminal_size 0.4 (terminal dimensions)
**Storage**: N/A (no persistent state)
**Testing**: `cargo test` (unit tests for chart rendering, response parsing, argument validation)
**Target Platform**: macOS, Linux (any platform with Rust toolchain and Unicode terminal)
**Project Type**: Single binary CLI application
**Performance Goals**: Chart displayed within 3 seconds including network fetch (SC-001)
**Constraints**: No API keys required (SC-005), binary size minimized via release profile (LTO, strip)
**Scale/Scope**: Single user, 1-3 HTTP requests per invocation

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

Constitution is not yet established (template with placeholders). No gates to evaluate. Plan proceeds without constraints.

**Post-Phase 1 re-check**: No constitution violations. Design follows standard single-binary CLI patterns with clean separation of concerns.

## Project Structure

### Documentation (this feature)

```text
specs/001-cli-stock-ticker/
├── spec.md
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   ├── cli-interface.md # CLI flags, exit codes, output format
│   └── yahoo-finance-api.md  # External API contract
├── checklists/
│   └── requirements.md  # Spec quality checklist
└── tasks.md             # Phase 2 output (from /speckit.tasks)
```

### Source Code (repository root)

```text
src/
├── main.rs          # Entry point: parse args, orchestrate fetch/render loop
├── cli.rs           # Clap argument definitions (CliArgs struct)
├── api.rs           # Yahoo Finance HTTP client, response deserialization
├── model.rs         # Data types: PriceData, PricePoint, ChartSummary, TimeRange
├── chart.rs         # Braille canvas: pixel map, set_pixel, draw_line, render
├── render.rs        # Output composition: header, Y-axis, chart body, X-axis labels
└── json.rs          # JSON output serialization

tests/
├── cli_test.rs      # Argument parsing: defaults, env var, invalid range
├── api_test.rs      # Response deserialization from fixture JSON files
├── chart_test.rs    # Braille rendering: single pixel, line, full chart
├── render_test.rs   # Output formatting: header, axes, color stripping
└── fixtures/
    ├── aapl_1mo.json    # Real API response fixture
    ├── ibm_1d.json      # Intraday fixture
    └── invalid.json     # Error response fixture
```

**Structure Decision**: Single project layout. This is a standalone CLI binary with no library consumers, no frontend, no API server. All source lives under `src/` with one module per concern. Tests live in `tests/` with JSON fixtures for offline API response testing.

## Complexity Tracking

No constitution violations to justify. Design is intentionally minimal: 6 modules, 6 dependencies, linear data flow.

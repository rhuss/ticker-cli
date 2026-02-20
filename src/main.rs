mod api;
mod chart;
mod cli;
mod json;
mod model;
mod render;

use clap::Parser;
use std::process;

use cli::CliArgs;
use json::JsonOutput;
use model::ChartSummary;
use render::{get_terminal_width, should_use_color};

fn main() {
    let args = CliArgs::parse();
    let tickers = args.resolve_tickers();
    let range = args.range;
    let use_color = should_use_color(args.no_color);
    let terminal_width = get_terminal_width();

    let mut exit_code = 0;

    for (i, ticker) in tickers.iter().enumerate() {
        // Add delay between requests to respect rate limits
        if i > 0 {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }

        match api::fetch_chart(ticker, range) {
            Ok(data) => {
                let summary = ChartSummary::from_price_data(&data, range);

                if args.json {
                    let json_output = JsonOutput::from_data(&data, &summary, range);
                    match serde_json::to_string_pretty(&json_output) {
                        Ok(json_str) => println!("{}", json_str),
                        Err(e) => {
                            eprintln!("Error serializing JSON: {}", e);
                            exit_code = 3;
                        }
                    }
                } else {
                    // Print market-closed notice for intraday ranges
                    if range.is_intraday() && !summary.market_open {
                        println!("  Market closed. Showing last trading day.");
                        println!();
                    }

                    render::render_chart(
                        &data,
                        &summary,
                        range,
                        terminal_width,
                        use_color,
                        args.zero,
                    );
                }

                // Blank line between multiple tickers
                if i < tickers.len() - 1 {
                    println!();
                }
            }
            Err(e) => {
                eprintln!("Error ({}): {}", ticker, e);
                exit_code = e.exit_code();
            }
        }
    }

    if exit_code != 0 {
        process::exit(exit_code);
    }
}

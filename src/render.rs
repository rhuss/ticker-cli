use colored::Colorize;

use crate::chart::BrailleCanvas;
use crate::model::{ChartSummary, PriceData, TimeRange};

/// Default chart height in terminal rows.
const DEFAULT_CHART_HEIGHT: usize = 10;

/// Minimum terminal width to render a chart.
const MIN_TERMINAL_WIDTH: usize = 40;

/// Width reserved for Y-axis labels and border.
const Y_AXIS_WIDTH: usize = 10;

/// Render a full chart for one ticker to stdout.
pub fn render_chart(
    data: &PriceData,
    summary: &ChartSummary,
    range: TimeRange,
    terminal_width: usize,
    use_color: bool,
    zero_baseline: bool,
) {
    if terminal_width < MIN_TERMINAL_WIDTH {
        eprintln!(
            "Terminal too narrow (minimum {} columns required, got {}).",
            MIN_TERMINAL_WIDTH, terminal_width
        );
        return;
    }

    // Configure colored crate
    if !use_color {
        colored::control::set_override(false);
    }

    let chart_width = terminal_width.saturating_sub(Y_AXIS_WIDTH);
    let chart_height = DEFAULT_CHART_HEIGHT;

    // Print header line
    print_header(summary, use_color);

    // Collect close prices, filtering nulls
    let closes: Vec<(i64, f64)> = data
        .data_points
        .iter()
        .filter_map(|p| p.close.map(|c| (p.timestamp, c)))
        .collect();

    if closes.is_empty() {
        println!("  No price data available.");
        return;
    }

    // Determine Y-axis bounds
    let data_min = closes.iter().map(|(_, c)| *c).fold(f64::INFINITY, f64::min);
    let data_max = closes
        .iter()
        .map(|(_, c)| *c)
        .fold(f64::NEG_INFINITY, f64::max);

    let (y_min, y_max) = if zero_baseline {
        (0.0, data_max * 1.05)
    } else {
        let range_val = data_max - data_min;
        let padding = if range_val > 0.0 {
            range_val * 0.05
        } else {
            1.0
        };
        (data_min - padding, data_max + padding)
    };

    let y_range = y_max - y_min;
    if y_range <= 0.0 {
        println!("  No price variation in period.");
        return;
    }

    // Create braille canvas and plot data
    let mut canvas = BrailleCanvas::new(chart_width, chart_height);
    let pixel_w = canvas.pixel_width() as f64;
    let pixel_h = canvas.pixel_height() as f64;
    let n = closes.len();

    let points: Vec<(i32, i32)> = closes
        .iter()
        .enumerate()
        .map(|(i, (_, price))| {
            let px = if n > 1 {
                (i as f64 * (pixel_w - 1.0) / (n - 1) as f64).round() as i32
            } else {
                (pixel_w / 2.0) as i32
            };
            let py = ((y_max - price) / y_range * (pixel_h - 1.0)).round() as i32;
            let py = py.clamp(0, (pixel_h - 1.0) as i32);
            (px, py)
        })
        .collect();

    // Draw lines between consecutive points
    for pair in points.windows(2) {
        canvas.draw_line(pair[0].0, pair[0].1, pair[1].0, pair[1].1);
    }

    // Render chart with Y-axis labels
    let chart_lines = canvas.render();
    let y_labels = compute_y_labels(y_min, y_max, chart_height);

    for (row_idx, line) in chart_lines.iter().enumerate() {
        let label = &y_labels[row_idx];
        if label.is_empty() {
            print!("{:>width$}\u{2502}", "", width = Y_AXIS_WIDTH - 1);
        } else {
            print!("{:>width$}\u{2524}", label, width = Y_AXIS_WIDTH - 1);
        }
        println!("{}", line);
    }

    // X-axis border
    print!(
        "{:>width$}\u{2514}",
        "",
        width = Y_AXIS_WIDTH - 1
    );
    for _ in 0..chart_width {
        print!("\u{2500}");
    }
    println!();

    // X-axis labels
    let x_labels = format_x_labels(&closes, range, chart_width);
    print!("{:>width$} ", "", width = Y_AXIS_WIDTH - 1);
    println!("{}", x_labels);

    // Reset color override
    if !use_color {
        colored::control::unset_override();
    }
}

/// Print the header line with ticker, range, price, change, and high/low.
fn print_header(summary: &ChartSummary, use_color: bool) {
    let change_str = if summary.change_percent >= 0.0 {
        format!("+{:.2}%", summary.change_percent)
    } else {
        format!("{:.2}%", summary.change_percent)
    };

    let change_display = if use_color {
        if summary.change_percent >= 0.0 {
            change_str.green().to_string()
        } else {
            change_str.red().to_string()
        }
    } else {
        change_str
    };

    println!(
        "  {} {}  ${:.2} ({})  H:${:.2}  L:${:.2}",
        summary.ticker,
        summary.range_label,
        summary.current_price,
        change_display,
        summary.period_high,
        summary.period_low,
    );
}

/// Compute Y-axis labels for chart rows.
/// Labels at top, middle, and bottom rows; empty for others.
fn compute_y_labels(y_min: f64, y_max: f64, chart_height: usize) -> Vec<String> {
    let mut labels = vec![String::new(); chart_height];
    if chart_height == 0 {
        return labels;
    }

    labels[0] = format_price(y_max);
    labels[chart_height - 1] = format_price(y_min);

    if chart_height > 2 {
        let mid = chart_height / 2;
        let mid_val = y_min + (y_max - y_min) * (chart_height - 1 - mid) as f64 / (chart_height - 1) as f64;
        labels[mid] = format_price(mid_val);
    }

    labels
}

/// Format a price value for Y-axis display.
fn format_price(price: f64) -> String {
    if price >= 1000.0 {
        format!("${:.0}", price)
    } else if price >= 100.0 {
        format!("${:.1}", price)
    } else {
        format!("${:.2}", price)
    }
}

/// Generate X-axis labels for the chart.
pub fn format_x_labels(data: &[(i64, f64)], range: TimeRange, chart_width: usize) -> String {
    if data.is_empty() {
        return String::new();
    }

    let num_labels = 3.min(data.len());
    if num_labels == 0 {
        return String::new();
    }

    let mut label_parts: Vec<(usize, String)> = Vec::new();

    for i in 0..num_labels {
        let data_idx = if num_labels > 1 {
            i * (data.len() - 1) / (num_labels - 1)
        } else {
            0
        };
        let ts = data[data_idx].0;
        let label = format_timestamp(ts, range);
        let pos = if num_labels > 1 {
            i * chart_width / (num_labels - 1)
        } else {
            0
        };
        label_parts.push((pos, label));
    }

    // Build label line
    let mut line = vec![' '; chart_width];
    for (pos, label) in &label_parts {
        let start = (*pos).min(chart_width.saturating_sub(label.len()));
        for (j, ch) in label.chars().enumerate() {
            if start + j < chart_width {
                line[start + j] = ch;
            }
        }
    }

    line.iter().collect::<String>().trim_end().to_string()
}

/// Format a Unix timestamp according to the range.
fn format_timestamp(ts: i64, range: TimeRange) -> String {
    // Simple date formatting without chrono crate.
    // Convert epoch seconds to a basic date representation.
    let secs_per_day: i64 = 86400;
    let days_since_epoch = ts / secs_per_day;

    // Calculate year, month, day from days since Unix epoch (1970-01-01)
    let (year, month, day) = days_to_ymd(days_since_epoch);

    let month_names = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month_name = month_names[(month - 1).min(11) as usize];

    match range {
        TimeRange::Day1 => {
            let seconds_in_day = ((ts % secs_per_day) + secs_per_day) % secs_per_day;
            let hours = seconds_in_day / 3600;
            let minutes = (seconds_in_day % 3600) / 60;
            format!("{:02}:{:02}", hours, minutes)
        }
        TimeRange::Day5 => {
            let seconds_in_day = ((ts % secs_per_day) + secs_per_day) % secs_per_day;
            let hours = seconds_in_day / 3600;
            let minutes = (seconds_in_day % 3600) / 60;
            let weekday = weekday_name(days_since_epoch);
            format!("{} {:02}:{:02}", weekday, hours, minutes)
        }
        TimeRange::Month1 | TimeRange::Month3 => {
            format!("{} {:02}", month_name, day)
        }
        TimeRange::Month6 | TimeRange::Year1 => {
            month_name.to_string()
        }
        TimeRange::Year5 => {
            format!("{}", year)
        }
    }
}

/// Convert days since epoch to (year, month, day).
fn days_to_ymd(days: i64) -> (i32, i32, i32) {
    // Algorithm from http://howardhinnant.github.io/date_algorithms.html
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as i32, d as i32)
}

/// Get abbreviated weekday name from days since epoch.
fn weekday_name(days: i64) -> &'static str {
    // 1970-01-01 was a Thursday (4)
    let weekday = ((days % 7) + 7 + 4) % 7;
    match weekday {
        0 => "Sun",
        1 => "Mon",
        2 => "Tue",
        3 => "Wed",
        4 => "Thu",
        5 => "Fri",
        6 => "Sat",
        _ => "???",
    }
}

/// Determine terminal width, defaulting to 80 if detection fails.
pub fn get_terminal_width() -> usize {
    terminal_size::terminal_size()
        .map(|(w, _)| w.0 as usize)
        .unwrap_or(80)
}

/// Determine whether color output should be enabled.
pub fn should_use_color(no_color_flag: bool) -> bool {
    use std::io::IsTerminal;

    if no_color_flag {
        return false;
    }

    if std::env::var("NO_COLOR").is_ok() {
        return false;
    }

    std::io::stdout().is_terminal()
}

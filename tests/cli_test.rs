use std::str::FromStr;
use tick::model::TimeRange;

#[test]
fn test_valid_range_1d() {
    let range = TimeRange::from_str("1d").unwrap();
    assert_eq!(range, TimeRange::Day1);
    assert_eq!(range.api_range(), "1d");
    assert_eq!(range.interval(), "5m");
    assert!(range.is_intraday());
}

#[test]
fn test_valid_range_5d() {
    let range = TimeRange::from_str("5d").unwrap();
    assert_eq!(range, TimeRange::Day5);
    assert_eq!(range.interval(), "15m");
    assert!(range.is_intraday());
}

#[test]
fn test_valid_range_1mo() {
    let range = TimeRange::from_str("1mo").unwrap();
    assert_eq!(range, TimeRange::Month1);
    assert_eq!(range.api_range(), "1mo");
    assert_eq!(range.interval(), "1d");
    assert!(!range.is_intraday());
}

#[test]
fn test_valid_range_3mo() {
    let range = TimeRange::from_str("3mo").unwrap();
    assert_eq!(range, TimeRange::Month3);
}

#[test]
fn test_valid_range_6mo() {
    let range = TimeRange::from_str("6mo").unwrap();
    assert_eq!(range, TimeRange::Month6);
}

#[test]
fn test_valid_range_1y() {
    let range = TimeRange::from_str("1y").unwrap();
    assert_eq!(range, TimeRange::Year1);
    assert_eq!(range.interval(), "1wk");
}

#[test]
fn test_valid_range_5y() {
    let range = TimeRange::from_str("5y").unwrap();
    assert_eq!(range, TimeRange::Year5);
    assert_eq!(range.interval(), "1wk");
}

#[test]
fn test_invalid_range() {
    assert!(TimeRange::from_str("2w").is_err());
    assert!(TimeRange::from_str("10y").is_err());
    assert!(TimeRange::from_str("abc").is_err());
    assert!(TimeRange::from_str("").is_err());
}

#[test]
fn test_range_case_insensitive() {
    assert_eq!(TimeRange::from_str("1MO").unwrap(), TimeRange::Month1);
    assert_eq!(TimeRange::from_str("1Y").unwrap(), TimeRange::Year1);
    assert_eq!(TimeRange::from_str("5D").unwrap(), TimeRange::Day5);
}

#[test]
fn test_range_display() {
    assert_eq!(format!("{}", TimeRange::Month1), "1mo");
    assert_eq!(format!("{}", TimeRange::Year1), "1y");
    assert_eq!(format!("{}", TimeRange::Day1), "1d");
}

#[test]
fn test_range_labels() {
    assert_eq!(TimeRange::Day1.label(), "1D");
    assert_eq!(TimeRange::Month1.label(), "1M");
    assert_eq!(TimeRange::Year5.label(), "5Y");
}

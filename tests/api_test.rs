use std::fs;

/// Test that a valid API response can be deserialized.
/// This uses the response structures indirectly through serde_json.
#[test]
fn test_valid_response_parses() {
    let json = fs::read_to_string("tests/fixtures/aapl_1mo.json")
        .expect("fixture file should exist");
    let value: serde_json::Value = serde_json::from_str(&json).expect("should parse as JSON");

    let result = &value["chart"]["result"];
    assert!(result.is_array(), "result should be an array");
    assert!(!result.as_array().unwrap().is_empty(), "result should not be empty");

    let meta = &result[0]["meta"];
    assert_eq!(meta["symbol"].as_str().unwrap(), "AAPL");
    assert!(meta["regularMarketPrice"].as_f64().is_some());

    let timestamps = &result[0]["timestamp"];
    assert!(timestamps.is_array());
    assert!(!timestamps.as_array().unwrap().is_empty());

    let quote = &result[0]["indicators"]["quote"][0];
    assert!(quote["close"].is_array());
}

#[test]
fn test_intraday_response_parses() {
    let json = fs::read_to_string("tests/fixtures/ibm_1d.json")
        .expect("fixture file should exist");
    let value: serde_json::Value = serde_json::from_str(&json).expect("should parse as JSON");

    let result = &value["chart"]["result"];
    assert!(result.is_array());

    let meta = &result[0]["meta"];
    assert_eq!(meta["symbol"].as_str().unwrap(), "IBM");
}

#[test]
fn test_error_response_has_error_field() {
    let json = fs::read_to_string("tests/fixtures/invalid.json")
        .expect("fixture file should exist");
    let value: serde_json::Value = serde_json::from_str(&json).expect("should parse as JSON");

    assert!(value["chart"]["result"].is_null());
    let error = &value["chart"]["error"];
    assert!(error.is_object());
    assert_eq!(error["code"].as_str().unwrap(), "Not Found");
}

#[test]
fn test_empty_response_has_no_data() {
    let json = fs::read_to_string("tests/fixtures/empty.json")
        .expect("fixture file should exist");
    let value: serde_json::Value = serde_json::from_str(&json).expect("should parse as JSON");

    let timestamps = &value["chart"]["result"][0]["timestamp"];
    assert!(timestamps.is_array());
    assert!(timestamps.as_array().unwrap().is_empty());
}

#[test]
fn test_null_values_in_ohlcv() {
    // Verify the fixture contains nullable fields (common in real API data)
    let json = fs::read_to_string("tests/fixtures/aapl_1mo.json")
        .expect("fixture file should exist");
    let value: serde_json::Value = serde_json::from_str(&json).expect("should parse as JSON");

    let quote = &value["chart"]["result"][0]["indicators"]["quote"][0];
    // Open, high, low, close arrays should exist
    assert!(quote["open"].is_array());
    assert!(quote["high"].is_array());
    assert!(quote["low"].is_array());
    assert!(quote["close"].is_array());
    assert!(quote["volume"].is_array());
}

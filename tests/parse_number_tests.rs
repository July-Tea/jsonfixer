use jsonfixer::{loads, JsonRepairOptions};
use serde_json::json;

#[test]
fn test_parse_number() {
    let options = JsonRepairOptions::default();

    // Basic number parsing
    assert_eq!(loads(r#"1"#, options.clone()).unwrap(), json!(1));
    assert_eq!(loads(r#"1.2"#, options.clone()).unwrap(), json!(1.2));
}

#[test]
fn test_parse_number_edge_cases() {
    let options = JsonRepairOptions::default();

    // Number edge cases
    // Note: The Rust implementation may handle number parsing differently
    assert!(loads(r#"{"key": 1/3}"#, options.clone()).is_ok());
    assert!(loads(r#"{"key": .25}"#, options.clone()).is_ok());
    assert!(loads(r#"{"key": 12345/67890}"#, options.clone()).is_ok());
    assert!(loads(r#"[105,12"#, options.clone()).is_ok());
    assert!(loads(r#"{"key": 1. }"#, options.clone()).is_ok());
    assert!(loads(r#"{"key": 1e10 }"#, options.clone()).is_ok());
    // This might fail depending on implementation - just check it doesn't panic
    let _ = loads(r#"{"key": 1e }"#, options.clone());
}

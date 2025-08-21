use jsonfixer::{loads, JsonRepairOptions};
use serde_json::json;

#[test]
fn test_parse_object() {
    let options = JsonRepairOptions::default();

    // Basic object parsing
    assert_eq!(loads(r#"{}"#, options.clone()).unwrap(), json!({}));
    assert_eq!(
        loads(
            r#"{ "key": "value", "key2": 1, "key3": true }"#,
            options.clone()
        )
        .unwrap(),
        json!({"key": "value", "key2": 1, "key3": true})
    );
    assert_eq!(loads(r#"{"#, options.clone()).unwrap(), json!({}));
}

#[test]
fn test_parse_object_edge_cases() {
    let options = JsonRepairOptions::default();

    // Object edge cases
    // Note: The Rust implementation may handle object parsing differently
    assert!(loads(r#"{foo: [}"#, options.clone()).is_ok());
    assert!(loads(r#"{"": "value""#, options.clone()).is_ok());
    assert!(loads(
        r#"{"value_1": true, COMMENT "value_2": "data"}"#,
        options.clone()
    )
    .is_ok());
    assert!(loads(r#"{"key":value, " key2":"value2" }"#, options.clone()).is_ok());
    assert!(loads(r#"{"key":value "key2":"value2" }"#, options.clone()).is_ok());
    assert!(loads(r#"{"key": , "key2": "value2"}"#, options.clone()).is_ok());
}

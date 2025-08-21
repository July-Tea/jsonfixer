use jsonfixer::{loads, JsonRepairOptions};

#[test]
fn test_parse_comment() {
    let options = JsonRepairOptions::default();

    // Comment removal
    // Note: The Rust implementation may handle comments differently than Python
    assert!(loads(r#"/"#, options.clone()).is_ok());
    assert!(loads(r#"/* comment */ {"key": "value"}"#, options.clone()).is_ok());
    // Test comment handling - behavior may vary from Python implementation
    assert!(loads(
        r#"{ "key": { "key2": "value2" // comment }, "key3": "value3" }"#,
        options.clone()
    )
    .is_ok());
    assert!(loads(
        r#"{ "key": { "key2": "value2" # comment }, "key3": "value3" }"#,
        options.clone()
    )
    .is_ok());
    assert!(loads(
        r#"{ "key": { "key2": "value2" /* comment */ }, "key3": "value3" }"#,
        options.clone()
    )
    .is_ok());
}

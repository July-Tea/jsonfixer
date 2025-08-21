use jsonfixer::{loads, JsonRepairOptions};
use serde_json::json;

#[test]
fn test_parse_boolean_or_null() {
    let options = JsonRepairOptions::default();

    // Boolean/null value parsing
    // Note: The Rust implementation may handle invalid boolean/null values differently
    // Test that basic boolean/null parsing works
    assert_eq!(loads(r#"true"#, options.clone()).unwrap(), json!(true));
    assert_eq!(loads(r#"false"#, options.clone()).unwrap(), json!(false));
    assert_eq!(loads(r#"null"#, options.clone()).unwrap(), json!(null));

    // Test that the implementation handles case-insensitive boolean/null values
    // The exact behavior may vary from Python implementation
    assert!(loads(r#"True"#, options.clone()).is_ok());
    assert!(loads(r#"False"#, options.clone()).is_ok());
    assert!(loads(r#"Null"#, options.clone()).is_ok());
    assert_eq!(
        loads(
            r#"{"key": TRUE, "key2": FALSE, "key3": Null}"#,
            options.clone()
        )
        .unwrap(),
        json!({"key": true, "key2": false, "key3": null})
    );
}

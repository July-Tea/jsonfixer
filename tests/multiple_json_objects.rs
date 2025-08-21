use jsonfixer::{loads, JsonRepairOptions};
use serde_json::json;

#[test]
fn test_multiple_json_objects_basic() {
    let options = JsonRepairOptions::default();

    // Test basic multiple JSON objects
    let json_str = r#"{"name": "John"}{"age": 30}"#;
    let result = loads(json_str, options).unwrap();

    let expected = json!([
        {"name": "John"},
        {"age": 30}
    ]);
    assert_eq!(result, expected);
}

#[test]
fn test_multiple_json_objects_with_whitespace() {
    let options = JsonRepairOptions::default();

    // Test multiple JSON objects with whitespace between them
    let json_str = r#"{"name": "John"}   {"age": 30}  {"city": "NYC"}"#;
    let result = loads(json_str, options).unwrap();

    let expected = json!([
        {"name": "John"},
        {"age": 30},
        {"city": "NYC"}
    ]);
    assert_eq!(result, expected);
}

#[test]
fn test_multiple_json_objects_with_garbage() {
    let options = JsonRepairOptions::default();

    // Test multiple JSON objects with garbage characters between them
    // Note: The # comment is treated as a comment and ignored
    let json_str = r#"{"name": "John"}xyz{"age": 30}"#;
    let result = loads(json_str, options).unwrap();

    let expected = json!([
        {"name": "John"},
        {"age": 30}
    ]);
    assert_eq!(result, expected);
}

#[test]
fn test_multiple_json_objects_same_structure() {
    let options = JsonRepairOptions::default();

    // Test multiple JSON objects with same structure (should deduplicate)
    let json_str = r#"{"name": "John"}{"name": "John"}{"age": 30}"#;
    let result = loads(json_str, options).unwrap();

    let expected = json!([
        {"name": "John"},
        {"age": 30}
    ]);
    assert_eq!(result, expected);
}

#[test]
fn test_single_json_object_not_wrapped() {
    let options = JsonRepairOptions::default();

    // Test that single JSON object is not wrapped in array
    let json_str = r#"{"name": "John"}"#;
    let result = loads(json_str, options).unwrap();

    let expected = json!({"name": "John"});
    assert_eq!(result, expected);
}

#[test]
fn test_multiple_mixed_types() {
    let options = JsonRepairOptions::default();

    // Test multiple JSON objects of different types
    let json_str = r#"{"name": "John"}[1, 2, 3]"Hello""#;
    let result = loads(json_str, options).unwrap();

    let expected = json!([
        {"name": "John"},
        [1, 2, 3],
        "Hello"
    ]);
    assert_eq!(result, expected);
}

#[test]
fn test_multiple_json_with_logging() {
    let mut options = JsonRepairOptions::default();
    options.logging = true;

    let json_str = r#"{"name": "John"}{"age": 30}"#;
    let result = loads(json_str, options).unwrap();

    let expected = json!([
        {"name": "John"},
        {"age": 30}
    ]);
    assert_eq!(result, expected);
}

#[test]
fn test_streaming_json_scenarios() {
    let options = JsonRepairOptions::default();

    // Test scenarios that might occur in streaming JSON
    let test_cases = vec![
        // Incomplete object followed by complete one (Python treats as single object)
        (
            r#"{"key": "val", {"key2": "val2"}"#,
            json!({"key": "val", "key2": "val2"}),
        ),
        // Trailing comma scenario
        (
            r#"{"key": "val"}, {"key2": "val2"}"#,
            json!([{"key": "val"}, {"key2": "val2"}]),
        ),
        // Mixed quotes
        (
            r#"{"key": "val"}{'key2': 'val2'}"#,
            json!([{"key": "val"}, {"key2": "val2"}]),
        ),
    ];

    for (input, expected) in test_cases {
        let result = loads(input, options.clone()).unwrap();
        assert_eq!(result, expected, "Failed for input: {}", input);
    }
}

#[test]
fn test_edge_cases() {
    let options = JsonRepairOptions::default();

    // Test edge cases
    let test_cases = vec![
        // Empty string
        ("", json!(null)),
        // Only whitespace
        ("   ", json!(null)),
        // Single value with trailing garbage (Python returns empty string)
        ("42garbage", json!("")),
        // Multiple nulls with no separator (Python returns empty string)
        ("nullnull", json!("")),
    ];

    for (input, expected) in test_cases {
        let result = loads(input, options.clone()).unwrap_or(json!("ERROR"));
        assert_eq!(result, expected, "Failed for input: {}", input);
    }
}

#[test]
fn test_nested_json_objects() {
    let options = JsonRepairOptions::default();

    // Test nested JSON objects in multiple JSON context
    let json_str = r#"{"user": {"name": "John"}}{"data": [1, 2, {"nested": true}]}"#;
    let result = loads(json_str, options).unwrap();

    let expected = json!([
        {"user": {"name": "John"}},
        {"data": [1, 2, {"nested": true}]}
    ]);
    assert_eq!(result, expected);
}

#[test]
fn test_real_world_streaming_example() {
    let options = JsonRepairOptions::default();

    // Simulate a real-world streaming JSON scenario
    let json_str = r#"{"event": "start", "time": 123}{"event": "update", "time": 124}{"event": "end", "time": 125}"#;
    let result = loads(json_str, options).unwrap();

    let expected = json!([
        {"event": "start", "time": 123},
        {"event": "update", "time": 124},
        {"event": "end", "time": 125}
    ]);
    assert_eq!(result, expected);
}

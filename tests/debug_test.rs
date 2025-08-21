use jsonfixer::{loads, JsonRepairOptions};
use serde_json::json;

#[test]
fn test_simple_garbage_case() {
    let options = JsonRepairOptions::default();

    // Test simple case: garbage + valid JSON
    let json_str = r#"xyz{"age": 30}"#;
    let result = loads(json_str, options).unwrap();

    let expected = json!({"age": 30});
    assert_eq!(result, expected);
}

#[test]
fn test_debug_garbage_case() {
    let mut options = JsonRepairOptions::default();
    options.logging = true;

    // Debug the issue step by step
    let json_str = r#"{"name": "John"}xyz{"age": 30}"#;
    println!("Input: {}", json_str);

    let result = loads(json_str, options).unwrap();
    println!("Result: {}", result);
}

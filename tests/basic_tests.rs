use jsonfixer::{repair_json, JsonRepairOptions};

#[test]
fn test_valid_json() {
    let json = r#"{"name": "John", "age": 30, "city": "New York"}"#;
    let options = JsonRepairOptions::default();
    let result = repair_json(json, options).unwrap();
    assert_eq!(result, r#"{"age":30,"city":"New York","name":"John"}"#);
}

#[test]
fn test_missing_quotes() {
    let json = r#"{"name": John, "age": 30}"#;
    let options = JsonRepairOptions::default();
    let result = repair_json(json, options).unwrap();
    assert_eq!(result, r#"{"age":30,"name":"John"}"#);
}

#[test]
fn test_missing_colon() {
    let json = r#"{"name" "John", "age": 30}"#;
    let options = JsonRepairOptions::default();
    let result = repair_json(json, options).unwrap();
    assert_eq!(result, r#"{"age":30,"name":"John"}"#);
}

#[test]
fn test_mixed_quotes() {
    let json = r#"{'name': "John", "age": 30}"#;
    let options = JsonRepairOptions::default();
    let result = repair_json(json, options).unwrap();
    assert_eq!(result, r#"{"age":30,"name":"John"}"#);
}

#[test]
fn test_array_with_missing_commas() {
    let json = r#"[1 2 3 4]"#;
    let options = JsonRepairOptions::default();
    let result = repair_json(json, options).unwrap();
    assert_eq!(result, r#"[1,2,3,4]"#);
}

#[test]
fn test_trailing_comma() {
    let json = r#"[1, 2, 3,]"#;
    let options = JsonRepairOptions::default();
    let result = repair_json(json, options).unwrap();
    assert_eq!(result, r#"[1,2,3]"#);
}

#[test]
fn test_missing_braces() {
    let json = r#"{"name": "John""#;
    let options = JsonRepairOptions::default();
    let result = repair_json(json, options).unwrap();
    assert_eq!(result, r#"{"name":"John"}"#);
}

#[test]
fn test_boolean_and_null() {
    let json = r#"{"flag": true, "nothing": null, "count": false}"#;
    let options = JsonRepairOptions::default();
    let result = repair_json(json, options).unwrap();
    assert_eq!(result, r#"{"count":false,"flag":true,"nothing":null}"#);
}

#[test]
fn test_numbers() {
    let json = r#"{"integer": 42, "float": 3.14, "negative": -10, "scientific": 1.23e-4}"#;
    let options = JsonRepairOptions::default();
    let result = repair_json(json, options).unwrap();
    assert_eq!(
        result,
        r#"{"float":3.14,"integer":42,"negative":-10,"scientific":0.000123}"#
    );
}

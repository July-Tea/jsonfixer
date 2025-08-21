use jsonfixer::{from_reader, JsonRepairOptions};
use serde_json::json;
use std::io::Cursor;

#[test]
fn test_repair_json_from_file() {
    let options = JsonRepairOptions::default();

    // Note: File-based tests would require actual files on disk
    // For now, we'll test the equivalent functionality with from_reader
    let invalid_json = r#"{
  "_id": "5e8b8b8b8b8b8b8b8b8b8b8b",
  "index": 0,
  "guid": "5e8b8b8b8b8b8b8b8b8b8b8b",
  "isActive": true,
  "balance": "$3,000.00",
  "picture": "http://placehold.it/32x32",
  "age": 30,
  "eyeColor": "blue",
  "name": "John Doe",
  "gender": "male",
  "company": "ACME",
  "email": "john@acme.com",
  "phone": "+1 (555) 555-5555",
  "address": {
    "street": "123 Main St",
    "city": "New York",
    "state": "NY",
    "zip": "10001"
  },
  "about": "This is a test",
  "registered": "2020-01-01T00:00:00Z",
  "latitude": 40.7128,
  "longitude": -74.0060,
  "tags": ["tag1", "tag2", "tag3"],
  "friends": [
    {
      "id": 0,
      "name": "Jane Doe"
    }
  ],
  "greeting": "Hello, John Doe!",
  "favoriteFruit": "apple""#; // Missing closing brace

    // Test with from_reader (equivalent to file operations)
    let cursor = Cursor::new(invalid_json);
    let result = from_reader(cursor, options.clone()).unwrap();
    assert_eq!(result["name"], "John Doe");
    assert_eq!(result["age"], 30);
    assert!(result.is_object());

    // Test chunked processing (conceptual - Rust implementation may differ)
    let mut options_chunked = JsonRepairOptions::default();
    options_chunked.chunk_length = 2;
    let cursor_chunked = Cursor::new(invalid_json);
    let result_chunked = from_reader(cursor_chunked, options_chunked).unwrap();
    assert_eq!(result, result_chunked);

    // Test with logging
    let mut options_logging = JsonRepairOptions::default();
    options_logging.logging = true;
    let cursor_logging = Cursor::new(invalid_json);
    let result_logging = from_reader(cursor_logging, options_logging).unwrap();
    assert_eq!(result, result_logging);
}

#[test]
fn test_from_reader() {
    let options = JsonRepairOptions::default();

    // Test reading from a cursor (simulates any reader)
    let json_data = r#"{"key": "value", "array": [1, 2, 3]}"#;
    let cursor = Cursor::new(json_data);
    let result = from_reader(cursor, options).unwrap();

    assert_eq!(result, json!({"key": "value", "array": [1, 2, 3]}));
}

#[test]
fn test_large_file_handling() {
    let options = JsonRepairOptions::default();

    // Create a large content with many 'x' characters
    let large_content = "x".repeat(5_000_000); // 5MB
    let large_json = format!(r#"{{"data": "{}"}}"#, large_content);

    // Test that the library can handle large content
    let cursor = Cursor::new(large_json);
    let result = from_reader(cursor, options).unwrap();
    assert!(result.is_object());
    assert!(result["data"].is_string());
    assert_eq!(result["data"].as_str().unwrap().len(), 5_000_000);
}

use jsonfixer::{loads, JsonRepairOptions};
use serde_json::json;
use std::time::Instant;

// Performance thresholds in microseconds
const FAST_THRESHOLD: u128 = 1000; // 1000 microseconds for optimized cases (debug mode)
const NORMAL_THRESHOLD: u128 = 3000; // 3 milliseconds for most tests

fn measure_performance<F>(f: F) -> u128
where
    F: FnOnce(),
{
    let start = Instant::now();
    f();
    start.elapsed().as_micros()
}

#[test]
fn test_true_true_correct() {
    let mut options = JsonRepairOptions::default();
    options.return_objects = true;
    options.skip_json_loads = true;

    let valid_json = r#"{"key": "value", "number": 42, "bool": true}"#;

    let duration = measure_performance(|| {
        let result = loads(valid_json, options.clone()).unwrap();
        assert_eq!(result, json!({"key": "value", "number": 42, "bool": true}));
    });

    assert!(
        duration < FAST_THRESHOLD,
        "Performance test failed: {}μs > {}μs",
        duration,
        FAST_THRESHOLD
    );
}

#[test]
fn test_true_true_incorrect() {
    let mut options = JsonRepairOptions::default();
    options.return_objects = true;
    options.skip_json_loads = true;

    let invalid_json = r#"{"key": "value", "number": 42, "bool": "#;

    let duration = measure_performance(|| {
        let result = loads(invalid_json, options.clone()).unwrap();
        assert_eq!(result, json!({"key": "value", "number": 42, "bool": null}));
    });

    assert!(
        duration < NORMAL_THRESHOLD,
        "Performance test failed: {}μs > {}μs",
        duration,
        NORMAL_THRESHOLD
    );
}

#[test]
fn test_true_false_correct() {
    let mut options = JsonRepairOptions::default();
    options.return_objects = true;
    options.skip_json_loads = false;

    let valid_json = r#"{"key": "value", "number": 42, "bool": true}"#;

    let duration = measure_performance(|| {
        let result = loads(valid_json, options.clone()).unwrap();
        assert_eq!(result, json!({"key": "value", "number": 42, "bool": true}));
    });

    assert!(
        duration < NORMAL_THRESHOLD,
        "Performance test failed: {}μs > {}μs",
        duration,
        NORMAL_THRESHOLD
    );
}

#[test]
fn test_true_false_incorrect() {
    let mut options = JsonRepairOptions::default();
    options.return_objects = true;
    options.skip_json_loads = false;

    let invalid_json = r#"{"key": "value", "number": 42, "bool": "#;

    let duration = measure_performance(|| {
        let result = loads(invalid_json, options.clone()).unwrap();
        assert_eq!(result, json!({"key": "value", "number": 42, "bool": null}));
    });

    assert!(
        duration < NORMAL_THRESHOLD,
        "Performance test failed: {}μs > {}μs",
        duration,
        NORMAL_THRESHOLD
    );
}

#[test]
fn test_false_true_correct() {
    let mut options = JsonRepairOptions::default();
    options.return_objects = false;
    options.skip_json_loads = true;

    let valid_json = r#"{"key": "value", "number": 42, "bool": true}"#;

    let duration = measure_performance(|| {
        let result = loads(valid_json, options.clone()).unwrap();
        assert!(result.is_object());
    });

    assert!(
        duration < NORMAL_THRESHOLD,
        "Performance test failed: {}μs > {}μs",
        duration,
        NORMAL_THRESHOLD
    );
}

#[test]
fn test_false_true_incorrect() {
    let mut options = JsonRepairOptions::default();
    options.return_objects = false;
    options.skip_json_loads = true;

    let invalid_json = r#"{"key": "value", "number": 42, "bool": "#;

    let duration = measure_performance(|| {
        let result = loads(invalid_json, options.clone()).unwrap();
        assert!(result.is_object());
    });

    assert!(
        duration < NORMAL_THRESHOLD,
        "Performance test failed: {}μs > {}μs",
        duration,
        NORMAL_THRESHOLD
    );
}

#[test]
fn test_false_false_correct() {
    let mut options = JsonRepairOptions::default();
    options.return_objects = false;
    options.skip_json_loads = false;

    let valid_json = r#"{"key": "value", "number": 42, "bool": true}"#;

    let duration = measure_performance(|| {
        let result = loads(valid_json, options.clone()).unwrap();
        assert!(result.is_object());
    });

    assert!(
        duration < NORMAL_THRESHOLD,
        "Performance test failed: {}μs > {}μs",
        duration,
        NORMAL_THRESHOLD
    );
}

#[test]
fn test_false_false_incorrect() {
    let mut options = JsonRepairOptions::default();
    options.return_objects = false;
    options.skip_json_loads = false;

    let invalid_json = r#"{"key": "value", "number": 42, "bool": "#;

    let duration = measure_performance(|| {
        let result = loads(invalid_json, options.clone()).unwrap();
        assert!(result.is_object());
    });

    assert!(
        duration < NORMAL_THRESHOLD,
        "Performance test failed: {}μs > {}μs",
        duration,
        NORMAL_THRESHOLD
    );
}

// Additional performance tests for large JSON
#[test]
fn test_large_json_performance() {
    let mut options = JsonRepairOptions::default();
    options.return_objects = true;

    // Create a large JSON array
    let large_json = (0..1000)
        .map(|i| {
            format!(
                r#"{{"id": {}, "name": "Item {}", "value": {}}}"#,
                i,
                i,
                i * 2
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let large_json = format!("[{}]", large_json);

    let duration = measure_performance(|| {
        let result = loads(&large_json, options.clone()).unwrap();
        assert!(result.is_array());
        assert_eq!(result.as_array().unwrap().len(), 1000);
    });

    // Larger threshold for big JSON
    assert!(
        duration < 10000,
        "Large JSON performance test failed: {}μs > 10000μs",
        duration
    );
}

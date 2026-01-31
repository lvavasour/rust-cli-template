//! Unit tests for core library functionality.

use mycli_core::validate_input;

#[test]
fn test_validate_various_inputs() {
    // Valid inputs
    assert!(validate_input("test").is_ok());
    assert!(validate_input("a").is_ok());
    assert!(validate_input("123").is_ok());

    // Invalid inputs
    assert!(validate_input("").is_err());
}

#[test]
fn test_error_message() {
    let result = validate_input("");
    assert!(result.is_err());

    if let Err(e) = result {
        assert!(e.to_string().contains("cannot be empty"));
    }
}

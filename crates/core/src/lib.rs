//! Core library crate providing shared functionality.
//!
//! This crate contains shared types, utilities, and business logic
//! that can be used by multiple binaries in the workspace.

pub mod error;

/// Example utility function
///
/// # Errors
///
/// Returns an error if the input is empty.
pub fn validate_input(input: &str) -> Result<(), error::CoreError> {
    if input.is_empty() {
        return Err(error::CoreError::InvalidInput(
            "Input cannot be empty".to_string(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_input_success() {
        assert!(validate_input("hello").is_ok());
    }

    #[test]
    fn test_validate_input_empty() {
        assert!(validate_input("").is_err());
    }
}

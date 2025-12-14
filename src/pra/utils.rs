//! PRA Utilities
//!
//! Utility functions for page replacement algorithms.

use rand::Rng;

/// Generate a random reference string for testing/practice
pub fn generate_reference_string(length: usize, max_page: i32) -> Vec<i32> {
    let mut rng = rand::thread_rng();
    (0..length).map(|_| rng.gen_range(0..=max_page)).collect()
}

/// Validate reference string and frame count
pub fn validate_input(reference_string: &[i32], num_frames: usize) -> Result<(), String> {
    if reference_string.is_empty() {
        return Err("Reference string is empty".to_string());
    }

    if num_frames == 0 {
        return Err("Number of frames must be greater than 0".to_string());
    }

    for &page in reference_string {
        if page < 0 {
            return Err(format!("Invalid page number: {}", page));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_reference_string() {
        let ref_string = generate_reference_string(10, 5);
        assert_eq!(ref_string.len(), 10);
        for &page in &ref_string {
            assert!(page >= 0 && page <= 5);
        }
    }

    #[test]
    fn test_validate_input() {
        assert!(validate_input(&vec![1, 2, 3], 3).is_ok());
        assert!(validate_input(&vec![], 3).is_err());
        assert!(validate_input(&vec![1, 2, 3], 0).is_err());
        assert!(validate_input(&vec![1, -1, 3], 3).is_err());
    }
}

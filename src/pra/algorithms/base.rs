//! Base page replacer trait

use crate::pra::models::PageResult;

/// Trait that all page replacement algorithms must implement
pub trait PageReplacer: Send + Sync {
    /// Execute the page replacement algorithm
    ///
    /// # Arguments
    ///
    /// * `reference_string` - Sequence of page references
    /// * `num_frames` - Number of available frames
    ///
    /// # Returns
    ///
    /// A `PageResult` containing steps and metrics
    fn replace(&self, reference_string: &[i32], num_frames: usize) -> PageResult;

    /// Get the name of the page replacement algorithm
    fn name(&self) -> &str;
}

//! Page Replacement Algorithm (PRA) Module
//!
//! This module contains implementations of various page replacement algorithms,
//! frame models, and results.

pub mod algorithms;
pub mod models;
pub mod utils;

pub use algorithms::{PageReplacer, ReplacerType};
pub use models::{Frame, PageResult};

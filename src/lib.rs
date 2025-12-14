// QuantumQueue Library - CPU Scheduling & Page Replacement Practice Application
//! A comprehensive library for simulating and visualizing CPU scheduling algorithms
//! and page replacement algorithms.
//!
//! # Modules
//!
//! - `cpu`: CPU scheduling algorithms and models
//! - `pra`: Page Replacement Algorithm implementations
//! - `ui`: User interface components
//! - `themes`: Theme management and definitions
//! - `utils`: Utility functions and helpers

pub mod cpu;
pub mod pra;
pub mod themes;
pub mod ui;
pub mod utils;

// Re-export commonly used types
pub use cpu::{
    algorithms::{Scheduler, SchedulerType},
    models::{Process, SchedulingResult},
};

pub use pra::{
    algorithms::{PageReplacer, ReplacerType},
    models::{Frame, PageResult},
};

pub use themes::ThemeManager;

/// Application-wide error type
pub type Result<T> = anyhow::Result<T>;

/// Application version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Application name
pub const APP_NAME: &str = "QuantumQueue";

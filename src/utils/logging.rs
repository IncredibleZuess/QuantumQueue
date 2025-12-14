//! Logging utilities

use log::LevelFilter;

/// Initialize logging
pub fn init_logging() {
    env_logger::Builder::new()
        .filter_level(LevelFilter::Info)
        .filter_module("quantum_queue", LevelFilter::Debug)
        .init();

    log::info!("Logging initialized");
}

/// Log an error with context
pub fn log_error(context: &str, error: &dyn std::error::Error) {
    log::error!("{}: {}", context, error);
}

/// Log performance metrics
pub fn log_performance(operation: &str, duration_ms: u128) {
    if duration_ms > 100 {
        log::warn!("{} took {}ms", operation, duration_ms);
    } else {
        log::debug!("{} took {}ms", operation, duration_ms);
    }
}

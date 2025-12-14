//! Utility Module
//!
//! Shared utility functions across the application.

pub mod config;
pub mod logging;

pub use config::AppConfig;

/// Format time duration in a human-readable format
pub fn format_duration(seconds: i32) -> String {
    if seconds < 60 {
        format!("{}s", seconds)
    } else {
        let mins = seconds / 60;
        let secs = seconds % 60;
        format!("{}m {}s", mins, secs)
    }
}

/// Calculate percentage
pub fn percentage(part: f64, total: f64) -> f64 {
    if total == 0.0 {
        0.0
    } else {
        (part / total) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_duration() {
        assert_eq!(format_duration(30), "30s");
        assert_eq!(format_duration(90), "1m 30s");
        assert_eq!(format_duration(125), "2m 5s");
    }

    #[test]
    fn test_percentage() {
        assert_eq!(percentage(50.0, 100.0), 50.0);
        assert_eq!(percentage(25.0, 100.0), 25.0);
        assert_eq!(percentage(0.0, 100.0), 0.0);
        assert_eq!(percentage(50.0, 0.0), 0.0);
    }
}

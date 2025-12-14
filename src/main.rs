
//! QuantumQueue - CPU Scheduling & Page Replacement Practice Application
//!
//! A modern, interactive application for learning and practicing CPU scheduling
//! and page replacement algorithms, built with Rust and egui.

use eframe::egui;
use quantum_queue::ui::QuantumQueueApp;
use quantum_queue::utils::{config::AppConfig, logging};

fn main() -> Result<(), eframe::Error> {
    // Initialize logging
    logging::init_logging();
    log::info!("Starting QuantumQueue v{}", quantum_queue::VERSION);

    // Load configuration
    let config = AppConfig::load().unwrap_or_default();

    // Configure native options
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([config.window_width as f32, config.window_height as f32])
            .with_min_inner_size([800.0, 600.0])
            .with_icon(load_icon()),
        default_theme: eframe::Theme::Dark,
        ..Default::default()
    };

    // Run the application
    eframe::run_native(
        "QuantumQueue",
        options,
        Box::new(|cc| Box::new(QuantumQueueApp::new(cc))),
    )
}

/// Load application icon
fn load_icon() -> egui::IconData {
    // TODO: Load actual icon from assets
    // For now, return a simple default icon
    egui::IconData {
        rgba: vec![255; 32 * 32 * 4],
        width: 32,
        height: 32,
    }
}
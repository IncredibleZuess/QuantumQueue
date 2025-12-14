//! Settings View

use crate::themes::ThemeManager;
use eframe::egui;

/// Settings view state
#[derive(Default)]
pub struct SettingsView {}

impl SettingsView {
    /// Render the settings view
    pub fn render(&mut self, ui: &mut egui::Ui, theme_manager: &mut ThemeManager) {
        ui.heading("Settings");
        ui.separator();

        ui.group(|ui| {
            ui.heading("Appearance");

            ui.horizontal(|ui| {
                ui.label("Theme:");
                let available_themes: Vec<String> = theme_manager.available_themes()
                    .iter()
                    .map(|s| s.to_string())
                    .collect();
                let current = theme_manager.current_theme_name().to_string();

                egui::ComboBox::from_label("")
                    .selected_text(&current)
                    .show_ui(ui, |ui| {
                        for theme_name in available_themes {
                            if ui.selectable_label(&theme_name == &current, &theme_name).clicked() {
                                theme_manager.set_theme(&theme_name);
                            }
                        }
                    });
            });
        });

        ui.add_space(20.0);

        ui.group(|ui| {
            ui.heading("About");
            ui.label(format!("QuantumQueue v{}", crate::VERSION));
            ui.label("CPU Scheduling & Page Replacement Practice Application");
            ui.separator();
            ui.label("Built with Rust 🦀 and egui");
        });
    }
}

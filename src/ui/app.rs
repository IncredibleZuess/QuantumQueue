//! Main Application UI
//!
//! This is the main application structure using egui.

use crate::themes::ThemeManager;
use crate::ui::views::{CPUView, HelpView, PRAView, SettingsView};
use eframe::egui;
use serde::{Deserialize, Serialize};

/// Main application state
#[derive(Serialize, Deserialize)]
pub struct QuantumQueueApp {
    /// Current view/page
    #[serde(skip)]
    #[serde(default)]
    current_view: View,

    /// Theme manager
    #[serde(skip)]
    theme_manager: ThemeManager,

    /// Sidebar collapsed state
    sidebar_collapsed: bool,

    /// CPU view state
    #[serde(skip)]
    cpu_view: CPUView,

    /// PRA view state
    #[serde(skip)]
    pra_view: PRAView,

    /// Settings view state
    #[serde(skip)]
    settings_view: SettingsView,

    /// Help view state
    #[serde(skip)]
    help_view: HelpView,
}

/// Available views in the application
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    CPU,
    PRA,
    Settings,
    Help,
}

impl Default for View {
    fn default() -> Self {
        View::CPU
    }
}

impl Default for QuantumQueueApp {
    fn default() -> Self {
        Self {
            current_view: View::CPU,
            theme_manager: ThemeManager::default(),
            sidebar_collapsed: false,
            cpu_view: CPUView::default(),
            pra_view: PRAView::default(),
            settings_view: SettingsView::default(),
            help_view: HelpView::default(),
        }
    }
}

impl QuantumQueueApp {
    /// Create a new application instance
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // TODO: Implement state persistence if needed
        Default::default()
    }
}

impl eframe::App for QuantumQueueApp {
    /// Called each frame to update the UI
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Apply current theme
        ctx.set_visuals(self.theme_manager.current_theme().to_egui_visuals());

        // Top panel for title bar
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔄 QuantumQueue");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("❌").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if ui.button("⊡").clicked() {
                        // Maximize/restore
                    }
                    if ui.button("−").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                });
            });
        });

        // Left sidebar for navigation
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .default_width(if self.sidebar_collapsed { 50.0 } else { 200.0 })
            .show(ctx, |ui| {
                self.render_sidebar(ui);
            });

        // Central panel for main content
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.current_view {
                View::CPU => self.cpu_view.render(ui),
                View::PRA => self.pra_view.render(ui),
                View::Settings => self.settings_view.render(ui, &mut self.theme_manager),
                View::Help => self.help_view.render(ui),
            }
        });
    }

    /// Called on shutdown to save state
    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        // TODO: Implement state persistence if needed
    }
}

impl QuantumQueueApp {
    /// Render the sidebar navigation
    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.add_space(10.0);

            if !self.sidebar_collapsed {
                ui.heading("Navigation");
                ui.separator();
            }

            // Navigation buttons
            if self.sidebar_button(ui, "📊", "CPU Scheduling", !self.sidebar_collapsed) {
                self.current_view = View::CPU;
            }

            if self.sidebar_button(ui, "📄", "Page Replacement", !self.sidebar_collapsed) {
                self.current_view = View::PRA;
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            if self.sidebar_button(ui, "⚙️", "Settings", !self.sidebar_collapsed) {
                self.current_view = View::Settings;
            }

            if self.sidebar_button(ui, "❓", "Help", !self.sidebar_collapsed) {
                self.current_view = View::Help;
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.add_space(10.0);
                if ui
                    .button(if self.sidebar_collapsed { "▶" } else { "◀" })
                    .clicked()
                {
                    self.sidebar_collapsed = !self.sidebar_collapsed;
                }
            });
        });
    }

    /// Helper to create sidebar buttons
    fn sidebar_button(&self, ui: &mut egui::Ui, icon: &str, label: &str, show_label: bool) -> bool {
        let text = if show_label {
            format!("{} {}", icon, label)
        } else {
            icon.to_string()
        };

        ui.add(egui::Button::new(text).min_size(egui::vec2(
            if show_label { 180.0 } else { 40.0 },
            35.0,
        )))
        .clicked()
    }
}

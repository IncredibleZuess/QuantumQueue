//! Page Replacement Algorithm View

use crate::pra::{algorithms::ReplacerType, models::PageResult, utils};
use eframe::egui;

/// PRA view state
#[derive(Default)]
pub struct PRAView {
    /// Reference string
    reference_string: String,
    /// Number of frames
    num_frames: usize,
    /// Selected algorithm
    selected_algorithm: usize,
    /// Current result
    result: Option<PageResult>,
}

impl PRAView {
    /// Render the PRA view
    pub fn render(&mut self, ui: &mut egui::Ui) {
        ui.heading("Page Replacement Algorithms");
        ui.separator();

        ui.horizontal(|ui| {
            // Left panel: Input
            ui.group(|ui| {
                ui.set_min_width(300.0);
                ui.vertical(|ui| {
                    ui.heading("Input");

                    ui.label("Reference String (comma-separated):");
                    ui.text_edit_singleline(&mut self.reference_string);

                    ui.horizontal(|ui| {
                        ui.label("Number of Frames:");
                        ui.add(egui::DragValue::new(&mut self.num_frames).speed(1).clamp_range(1..=20));
                    });

                    if ui.button("🎲 Generate Random").clicked() {
                        let ref_str = utils::generate_reference_string(20, 9);
                        self.reference_string =
                            ref_str.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
                        self.num_frames = 3;
                    }

                    if ui.button("🗑️ Clear").clicked() {
                        self.reference_string.clear();
                        self.result = None;
                    }
                });
            });

            ui.separator();

            // Right panel: Algorithm and results
            ui.group(|ui| {
                ui.set_min_width(400.0);
                ui.vertical(|ui| {
                    ui.heading("Algorithm");

                    let algorithms = ReplacerType::all();
                    egui::ComboBox::from_label("Select Algorithm")
                        .selected_text(algorithms[self.selected_algorithm].name())
                        .show_ui(ui, |ui| {
                            for (i, algo) in algorithms.iter().enumerate() {
                                ui.selectable_value(&mut self.selected_algorithm, i, algo.name());
                            }
                        });

                    ui.separator();

                    if ui.button("▶️ Run Algorithm").clicked() {
                        // Parse reference string
                        let ref_str: Result<Vec<i32>, _> = self
                            .reference_string
                            .split(',')
                            .map(|s| s.trim().parse())
                            .collect();

                        if let Ok(ref_str) = ref_str {
                            if utils::validate_input(&ref_str, self.num_frames).is_ok() {
                                let replacer = algorithms[self.selected_algorithm].create();
                                self.result = Some(replacer.replace(&ref_str, self.num_frames));
                            }
                        }
                    }

                    ui.separator();

                    // Display results
                    if let Some(result) = &self.result {
                        egui::ScrollArea::vertical()
                            .max_height(500.0)
                            .show(ui, |ui| {
                                ui.heading("📊 Results");
                                
                                ui.group(|ui| {
                                    ui.heading("Statistics");
                                    ui.horizontal(|ui| {
                                        ui.label("❌ Page Faults:");
                                        ui.strong(format!("{}", result.page_faults));
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("✅ Page Hits:");
                                        ui.strong(format!("{}", result.page_hits));
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("📉 Fault Rate:");
                                        ui.strong(format!("{:.2}%", result.fault_rate));
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("📈 Hit Rate:");
                                        ui.strong(format!("{:.2}%", result.hit_rate));
                                    });
                                });

                                ui.add_space(10.0);
                                ui.separator();
                                
                                ui.heading("Execution Steps");
                                use egui_extras::{TableBuilder, Column};
                                
                                TableBuilder::new(ui)
                                    .striped(true)
                                    .resizable(false)
                                    .column(Column::auto().at_least(50.0))
                                    .column(Column::auto().at_least(50.0))
                                    .column(Column::remainder())
                                    .column(Column::auto().at_least(70.0))
                                    .header(20.0, |mut header| {
                                        header.col(|ui| { ui.strong("Step"); });
                                        header.col(|ui| { ui.strong("Page"); });
                                        header.col(|ui| { ui.strong("Frames"); });
                                        header.col(|ui| { ui.strong("Status"); });
                                    })
                                    .body(|mut body| {
                                        for step in &result.steps {
                                            body.row(18.0, |mut row| {
                                                row.col(|ui| { ui.label(format!("{}", step.step)); });
                                                row.col(|ui| { ui.label(format!("{}", step.page)); });
                                                row.col(|ui| {
                                                    ui.horizontal(|ui| {
                                                        for (i, frame) in step.frames.iter().enumerate() {
                                                            if i > 0 { ui.label("|"); }
                                                            if let Some(page) = frame {
                                                                if *page == step.page {
                                                                    ui.colored_label(egui::Color32::from_rgb(100, 200, 100), format!("{}", page));
                                                                } else {
                                                                    ui.label(format!("{}", page));
                                                                }
                                                            } else {
                                                                ui.label("-");
                                                            }
                                                        }
                                                    });
                                                });
                                                row.col(|ui| {
                                                    if step.page_fault {
                                                        ui.colored_label(egui::Color32::from_rgb(255, 100, 100), "FAULT");
                                                    } else {
                                                        ui.colored_label(egui::Color32::from_rgb(100, 255, 100), "HIT");
                                                    }
                                                });
                                            });
                                        }
                                    });
                            });
                    }
                });
            });
        });
    }
}

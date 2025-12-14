//! CPU Scheduling View

use crate::cpu::{algorithms::SchedulerType, models::Process, utils};
use crate::cpu::models::SchedulingResult;
use eframe::egui;

/// CPU scheduling view state
#[derive(Default)]
pub struct CPUView {
    /// List of processes
    processes: Vec<Process>,
    /// Selected algorithm
    selected_algorithm: usize,
    /// Quantum for round robin
    quantum: i32,
    /// Current result (if any)
    result: Option<SchedulingResult>,
}

impl CPUView {
    /// Render the CPU scheduling view
    pub fn render(&mut self, ui: &mut egui::Ui) {
        ui.heading("CPU Scheduling Algorithms");
        ui.separator();

        ui.horizontal(|ui| {
            // Left panel: Process input
            ui.group(|ui| {
                ui.set_min_width(300.0);
                ui.vertical(|ui| {
                    ui.heading("Processes");

                    if ui.button("➕ Add Process").clicked() {
                        self.processes.push(Process::new(
                            format!("{}", (b'A' + self.processes.len() as u8) as char),
                            1,
                            0,
                            5,
                        ));
                    }

                    if ui.button("🎲 Generate Random").clicked() {
                        self.processes = utils::generate_random_processes(5, 10, 20);
                    }

                    if ui.button("🗑️ Clear All").clicked() {
                        self.processes.clear();
                        self.result = None;
                    }

                    ui.separator();

                    // Display process list
                    for process in self.processes.iter_mut() {
                        ui.horizontal(|ui| {
                            ui.label(&process.id);
                            ui.label("Priority:");
                            ui.add(egui::DragValue::new(&mut process.priority).speed(1));
                            ui.label("Arrival:");
                            ui.add(egui::DragValue::new(&mut process.arrival).speed(1));
                            ui.label("Burst:");
                            ui.add(egui::DragValue::new(&mut process.burst).speed(1));
                            if ui.button("❌").clicked() {
                                // Mark for removal (handle after loop)
                            }
                        });
                    }
                });
            });

            ui.separator();

            // Right panel: Algorithm selection and results
            ui.group(|ui| {
                ui.set_min_width(400.0);
                ui.vertical(|ui| {
                    ui.heading("Algorithm");

                    let algorithms = SchedulerType::all();
                    egui::ComboBox::from_label("Select Algorithm")
                        .selected_text(algorithms[self.selected_algorithm].name())
                        .show_ui(ui, |ui| {
                            for (i, algo) in algorithms.iter().enumerate() {
                                ui.selectable_value(&mut self.selected_algorithm, i, algo.name());
                            }
                        });

                    // Show quantum input for round robin algorithms
                    if self.selected_algorithm == 2 || self.selected_algorithm == 3 {
                        ui.horizontal(|ui| {
                            ui.label("Time Quantum:");
                            ui.add(egui::DragValue::new(&mut self.quantum).speed(1).clamp_range(1..=100));
                        });
                    }

                    ui.separator();

                    if ui.button("▶️ Run Algorithm").clicked() {
                        if let Ok(()) = utils::validate_processes(&self.processes) {
                            let scheduler = algorithms[self.selected_algorithm]
                                .create(Some(self.quantum));
                            self.result = Some(scheduler.schedule(&self.processes));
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
                                        ui.label("⏱️ Total Time:");
                                        ui.strong(format!("{}", result.total_time));
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("⌛ Avg Waiting Time:");
                                        ui.strong(format!("{:.2}", result.avg_waiting_time));
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("🔄 Avg Turnaround Time:");
                                        ui.strong(format!("{:.2}", result.avg_turnaround_time));
                                    });
                                    ui.horizontal(|ui| {
                                        ui.label("⚡ Avg Response Time:");
                                        ui.strong(format!("{:.2}", result.avg_response_time));
                                    });
                                });

                                ui.add_space(10.0);
                                
                                // Use Timeline component
                                use crate::ui::components::Timeline;
                                let timeline = Timeline::new(&result.timeline);
                                timeline.show(ui);

                                ui.add_space(10.0);
                                
                                // Process metrics table
                                ui.group(|ui| {
                                    ui.heading("Process Metrics");
                                    use egui_extras::{TableBuilder, Column};
                                    
                                    TableBuilder::new(ui)
                                        .striped(true)
                                        .column(Column::auto())
                                        .column(Column::auto())
                                        .column(Column::auto())
                                        .column(Column::auto())
                                        .column(Column::auto())
                                        .header(20.0, |mut header| {
                                            header.col(|ui| { ui.strong("Process"); });
                                            header.col(|ui| { ui.strong("Waiting"); });
                                            header.col(|ui| { ui.strong("Turnaround"); });
                                            header.col(|ui| { ui.strong("Response"); });
                                            header.col(|ui| { ui.strong("Completion"); });
                                        })
                                        .body(|mut body| {
                                            for metric in &result.metrics {
                                                body.row(18.0, |mut row| {
                                                    row.col(|ui| { ui.label(&metric.process_id); });
                                                    row.col(|ui| { ui.label(format!("{}", metric.waiting_time)); });
                                                    row.col(|ui| { ui.label(format!("{}", metric.turnaround_time)); });
                                                    row.col(|ui| { ui.label(format!("{}", metric.response_time)); });
                                                    row.col(|ui| { ui.label(format!("{}", metric.completion_time)); });
                                                });
                                            }
                                        });
                                });
                            });
                    }
                });
            });
        });
    }
}

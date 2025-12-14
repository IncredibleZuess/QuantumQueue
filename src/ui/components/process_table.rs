//! Process table component

use crate::cpu::models::Process;
use eframe::egui;

/// Reusable process table widget
pub struct ProcessTable<'a> {
    processes: &'a mut Vec<Process>,
}

impl<'a> ProcessTable<'a> {
    pub fn new(processes: &'a mut Vec<Process>) -> Self {
        Self { processes }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        use egui_extras::{TableBuilder, Column};

        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::auto().at_least(40.0)) // ID
            .column(Column::auto().at_least(60.0)) // Priority
            .column(Column::auto().at_least(60.0)) // Arrival
            .column(Column::auto().at_least(60.0)) // Burst
            .column(Column::auto().at_least(40.0)) // Delete
            .header(20.0, |mut header| {
                header.col(|ui| {
                    ui.strong("ID");
                });
                header.col(|ui| {
                    ui.strong("Priority");
                });
                header.col(|ui| {
                    ui.strong("Arrival");
                });
                header.col(|ui| {
                    ui.strong("Burst");
                });
                header.col(|ui| {
                    ui.strong("Action");
                });
            })
            .body(|body| {
                let num_rows = self.processes.len();
                body.rows(25.0, num_rows, |mut row| {
                    let row_index = row.index();
                    let process = &mut self.processes[row_index];

                    row.col(|ui| {
                        ui.label(&process.id);
                    });
                    row.col(|ui| {
                        ui.add(egui::DragValue::new(&mut process.priority).speed(1).clamp_range(0..=10));
                    });
                    row.col(|ui| {
                        ui.add(egui::DragValue::new(&mut process.arrival).speed(1).clamp_range(0..=100));
                    });
                    row.col(|ui| {
                        ui.add(egui::DragValue::new(&mut process.burst).speed(1).clamp_range(1..=100));
                    });
                    row.col(|ui| {
                        if ui.button("🗑").clicked() {
                            // Mark for deletion (handled outside)
                        }
                    });
                });
            });
    }
}

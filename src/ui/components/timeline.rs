//! Timeline visualization component

use eframe::egui;

/// Timeline/Gantt chart widget
pub struct Timeline<'a> {
    timeline: &'a [String],
}

impl<'a> Timeline<'a> {
    pub fn new(timeline: &'a [String]) -> Self {
        Self { timeline }
    }

    pub fn show(&self, ui: &mut egui::Ui) {
        if self.timeline.is_empty() {
            ui.label("No timeline data");
            return;
        }

        ui.heading("Gantt Chart");
        ui.separator();

        // Group consecutive identical process IDs
        let mut blocks: Vec<(String, usize, usize)> = Vec::new();
        let mut current_process = &self.timeline[0];
        let mut start = 0;

        for (i, process) in self.timeline.iter().enumerate().skip(1) {
            if process != current_process {
                blocks.push((current_process.clone(), start, i));
                current_process = process;
                start = i;
            }
        }
        blocks.push((current_process.clone(), start, self.timeline.len()));

        // Color palette for processes
        let colors = [
            egui::Color32::from_rgb(66, 135, 245),
            egui::Color32::from_rgb(245, 135, 66),
            egui::Color32::from_rgb(66, 245, 135),
            egui::Color32::from_rgb(245, 66, 135),
            egui::Color32::from_rgb(135, 66, 245),
            egui::Color32::from_rgb(245, 245, 66),
            egui::Color32::from_rgb(66, 245, 245),
        ];

        egui::ScrollArea::horizontal().show(ui, |ui| {
            ui.horizontal(|ui| {
                for (i, (process_id, start, end)) in blocks.iter().enumerate() {
                    let width = ((end - start) as f32) * 30.0;
                    let color = if process_id == "idle" {
                        egui::Color32::from_rgb(100, 100, 100)
                    } else {
                        colors[i % colors.len()]
                    };

                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(width, 40.0),
                        egui::Sense::hover(),
                    );

                    ui.painter().rect_filled(rect, 3.0, color);
                    ui.painter().rect_stroke(rect, 3.0, egui::Stroke::new(1.0, egui::Color32::BLACK));

                    let text = format!("{}", process_id);
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        text,
                        egui::FontId::proportional(14.0),
                        egui::Color32::WHITE,
                    );

                    if response.hovered() {
                        egui::show_tooltip_at_pointer(ui.ctx(), egui::Id::new(i), |ui| {
                            ui.label(format!("{}: {}→{}", process_id, start, end));
                        });
                    }
                }
            });

            // Time axis
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                for (_, start, end) in &blocks {
                    let width = ((end - start) as f32) * 30.0;
                    ui.allocate_exact_size(egui::vec2(width, 20.0), egui::Sense::hover());
                }
            });

            ui.horizontal(|ui| {
                let step = (self.timeline.len() / 10).max(1);
                for i in (0..=self.timeline.len()).step_by(step) {
                    ui.label(format!("{}", i));
                    if i < self.timeline.len() {
                        ui.add_space(30.0 * (step as f32) - 20.0);
                    }
                }
            });
        });
    }
}

//! Help View

use eframe::egui;

/// Help view state
#[derive(Default)]
pub struct HelpView {}

impl HelpView {
    /// Render the help view
    pub fn render(&mut self, ui: &mut egui::Ui) {
        ui.heading("Help & Documentation");
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.group(|ui| {
                ui.heading("CPU Scheduling Algorithms");
                ui.label("Practice various CPU scheduling algorithms:");
                ui.separator();

                ui.label("• FCFS (First Come First Served): Non-preemptive, processes executed in arrival order");
                ui.label("• SJF (Shortest Job First): Non-preemptive, shortest burst time first");
                ui.label("• SRT (Shortest Remaining Time): Preemptive SJF");
                ui.label("• Round Robin: Preemptive with time quantum");
                ui.label("• Priority Scheduling: Based on process priority");
            });

            ui.add_space(20.0);

            ui.group(|ui| {
                ui.heading("Page Replacement Algorithms");
                ui.label("Practice various page replacement algorithms:");
                ui.separator();

                ui.label("• FIFO: Replace the oldest page");
                ui.label("• LRU: Replace the least recently used page");
                ui.label("• Optimal: Replace the page not used for longest time (theoretical)");
                ui.label("• Clock: Circular buffer with reference bits");
                ui.label("• Second Chance: Enhanced FIFO with reference bits");
            });

            ui.add_space(20.0);

            ui.group(|ui| {
                ui.heading("How to Use");
                ui.separator();

                ui.label("1. Select CPU Scheduling or Page Replacement from the sidebar");
                ui.label("2. Add processes or enter reference string");
                ui.label("3. Choose an algorithm");
                ui.label("4. Click Run to see results");
                ui.label("5. Use the random generator for quick testing");
            });

            ui.add_space(20.0);

            ui.group(|ui| {
                ui.heading("Keyboard Shortcuts");
                ui.separator();

                ui.label("• Ctrl+Q: Quit application");
                ui.label("• Ctrl+R: Run selected algorithm");
                ui.label("• Ctrl+N: New/Clear input");
            });
        });
    }
}

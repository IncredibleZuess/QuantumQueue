//! Shortest Job First (SJF) Scheduler

use crate::cpu::algorithms::Scheduler;
use crate::cpu::models::{Process, SchedulingResult};
use std::collections::HashMap;

/// Shortest Job First (non-preemptive) scheduler
pub struct SJF;

impl Scheduler for SJF {
    fn schedule(&self, processes: &[Process]) -> SchedulingResult {
        // TODO: Implement SJF (non-preemptive) scheduling
        // Steps:
        // 1. At each decision point, select the process with shortest burst time
        // 2. Once a process starts, it runs to completion
        // 3. Build timeline and calculate metrics

        let mut timeline = Vec::new();
        let mut start_times = HashMap::new();
        let mut end_times = HashMap::new();
        let mut current_time = 0;

        let mut remaining_processes = processes.to_vec();

        while !remaining_processes.is_empty() {
            // Find available processes (arrived by current_time)
            let available: Vec<_> = remaining_processes
                .iter()
                .filter(|p| p.arrival <= current_time)
                .collect();

            if let Some(&selected) = available.iter().min_by_key(|p| p.burst) {
                let selected_id = selected.id.clone();
                start_times.entry(selected_id.clone()).or_insert(current_time);

                for _ in 0..selected.burst {
                    timeline.push(selected_id.clone());
                }

                current_time += selected.burst;
                end_times.insert(selected_id.clone(), current_time);

                remaining_processes.retain(|p| p.id != selected_id);
            } else {
                timeline.push("idle".to_string());
                current_time += 1;
            }
        }

        let metrics = self.calculate_metrics(processes, &timeline, &start_times, &end_times);
        SchedulingResult::new(self.name().to_string(), timeline, metrics)
    }

    fn name(&self) -> &str {
        "Shortest Job First (SJF)"
    }
}

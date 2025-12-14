//! FCFS with Priority Scheduler

use crate::cpu::algorithms::Scheduler;
use crate::cpu::models::{Process, SchedulingResult};
use std::collections::HashMap;

/// FCFS with Priority scheduler
pub struct FCFSPriority;

impl Scheduler for FCFSPriority {
    fn schedule(&self, processes: &[Process]) -> SchedulingResult {
        let mut timeline = Vec::new();
        let mut start_times = HashMap::new();
        let mut end_times = HashMap::new();
        let mut current_time = 0;
        let mut remaining = processes.to_vec();
        remaining.sort_by_key(|p| p.arrival);

        while !remaining.is_empty() {
            // Get processes that have arrived
            let available: Vec<_> = remaining
                .iter()
                .filter(|p| p.arrival <= current_time)
                .collect();

            if let Some(&selected) = available
                .iter()
                .max_by_key(|p| p.priority) // Higher priority first
            {
                let selected_id = selected.id.clone();
                start_times.entry(selected_id.clone()).or_insert(current_time);

                for _ in 0..selected.burst {
                    timeline.push(selected_id.clone());
                }

                current_time += selected.burst;
                end_times.insert(selected_id.clone(), current_time);
                remaining.retain(|p| p.id != selected_id);
            } else {
                timeline.push("idle".to_string());
                current_time += 1;
            }
        }

        let metrics = self.calculate_metrics(processes, &timeline, &start_times, &end_times);
        SchedulingResult::new(self.name().to_string(), timeline, metrics)
    }

    fn name(&self) -> &str {
        "FCFS with Priority"
    }
}

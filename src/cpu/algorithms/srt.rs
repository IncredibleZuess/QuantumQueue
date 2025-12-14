//! Shortest Remaining Time (SRT) Scheduler

use crate::cpu::algorithms::Scheduler;
use crate::cpu::models::{Process, SchedulingResult};
use std::collections::HashMap;

/// Shortest Remaining Time (preemptive SJF) scheduler
pub struct SRT;

impl Scheduler for SRT {
    fn schedule(&self, processes: &[Process]) -> SchedulingResult {
        // TODO: Implement SRT (preemptive SJF) scheduling
        // Steps:
        // 1. At each time unit, select process with shortest remaining time
        // 2. Process can be preempted if a shorter job arrives
        // 3. Build timeline and calculate metrics

        let mut timeline = Vec::new();
        let mut start_times = HashMap::new();
        let mut end_times = HashMap::new();
        let mut current_time = 0;

        let mut remaining: HashMap<String, i32> =
            processes.iter().map(|p| (p.id.clone(), p.burst)).collect();

        while remaining.values().any(|&r| r > 0) {
            // Find available processes with remaining time
            let available: Vec<_> = processes
                .iter()
                .filter(|p| p.arrival <= current_time && remaining[&p.id] > 0)
                .collect();

            if let Some(&selected) = available.iter().min_by_key(|p| remaining[&p.id]) {
                start_times
                    .entry(selected.id.clone())
                    .or_insert(current_time);

                timeline.push(selected.id.clone());
                *remaining.get_mut(&selected.id).unwrap() -= 1;
                current_time += 1;

                if remaining[&selected.id] == 0 {
                    end_times.insert(selected.id.clone(), current_time);
                }
            } else {
                timeline.push("idle".to_string());
                current_time += 1;
            }
        }

        let metrics = self.calculate_metrics(processes, &timeline, &start_times, &end_times);
        SchedulingResult::new(self.name().to_string(), timeline, metrics)
    }

    fn name(&self) -> &str {
        "Shortest Remaining Time (SRT)"
    }
}

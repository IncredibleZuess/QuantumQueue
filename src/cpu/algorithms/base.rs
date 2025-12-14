//! Base scheduler trait
//!
//! Defines the interface that all CPU scheduling algorithms must implement.

use crate::cpu::models::{Process, ProcessMetrics, SchedulingResult};
use std::collections::HashMap;

/// Trait that all CPU scheduling algorithms must implement
pub trait Scheduler: Send + Sync {
    /// Execute the scheduling algorithm
    ///
    /// # Arguments
    ///
    /// * `processes` - List of processes to schedule
    ///
    /// # Returns
    ///
    /// A `SchedulingResult` containing the timeline and metrics
    fn schedule(&self, processes: &[Process]) -> SchedulingResult;

    /// Get the name of the scheduling algorithm
    fn name(&self) -> &str;

    /// Calculate metrics for scheduled processes
    ///
    /// This is a helper method that can be used by concrete implementations
    fn calculate_metrics(
        &self,
        processes: &[Process],
        _timeline: &[String],
        start_times: &HashMap<String, i32>,
        end_times: &HashMap<String, i32>,
    ) -> Vec<ProcessMetrics> {
        let mut metrics = Vec::new();
        let original_bursts: HashMap<String, i32> =
            processes.iter().map(|p| (p.id.clone(), p.burst)).collect();

        for process in processes {
            let pid = &process.id;
            if let (Some(&start_time), Some(&completion_time)) =
                (start_times.get(pid), end_times.get(pid))
            {
                let turnaround_time = completion_time - process.arrival;
                let waiting_time = turnaround_time - original_bursts[pid];
                let response_time = start_time - process.arrival;

                metrics.push(ProcessMetrics::new(
                    pid.clone(),
                    waiting_time,
                    turnaround_time,
                    response_time,
                    completion_time,
                ));
            }
        }

        metrics
    }
}

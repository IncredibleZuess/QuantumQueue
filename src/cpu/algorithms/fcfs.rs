//! First Come First Served (FCFS) Scheduler

use crate::cpu::algorithms::Scheduler;
use crate::cpu::models::{Process, SchedulingResult};
use std::collections::HashMap;

/// First Come First Served scheduler
pub struct FCFS;

impl Scheduler for FCFS {
    fn schedule(&self, processes: &[Process]) -> SchedulingResult {
        // TODO: Implement FCFS scheduling algorithm
        // Steps:
        // 1. Sort processes by arrival time
        // 2. Execute each process in order until completion
        // 3. Build timeline showing process execution at each time unit
        // 4. Track start and end times for each process
        // 5. Calculate metrics and return result

        let mut sorted_processes = processes.to_vec();
        sorted_processes.sort_by_key(|p| p.arrival);

        let mut timeline = Vec::new();
        let mut start_times = HashMap::new();
        let mut end_times = HashMap::new();
        let mut current_time = 0;

        for process in &sorted_processes {
            // Handle idle time if process hasn't arrived yet
            if current_time < process.arrival {
                for _ in current_time..process.arrival {
                    timeline.push("idle".to_string());
                }
                current_time = process.arrival;
            }

            // Record start time if first execution of this process
            start_times.entry(process.id.clone()).or_insert(current_time);

            // Execute process
            for _ in 0..process.burst {
                timeline.push(process.id.clone());
            }

            current_time += process.burst;
            end_times.insert(process.id.clone(), current_time);
        }

        let metrics = self.calculate_metrics(processes, &timeline, &start_times, &end_times);
        SchedulingResult::new(self.name().to_string(), timeline, metrics)
    }

    fn name(&self) -> &str {
        "First Come First Served (FCFS)"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fcfs_basic() {
        let processes = vec![
            Process::new("A".to_string(), 0, 0, 3),
            Process::new("B".to_string(), 0, 1, 5),
            Process::new("C".to_string(), 0, 2, 2),
        ];

        let scheduler = FCFS;
        let result = scheduler.schedule(&processes);

        assert_eq!(result.algorithm_name, "First Come First Served (FCFS)");
        assert!(result.total_time > 0);
    }
}

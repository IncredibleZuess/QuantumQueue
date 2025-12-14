//! Round Robin Scheduler

use crate::cpu::algorithms::Scheduler;
use crate::cpu::models::{Process, SchedulingResult};
use std::collections::{HashMap, VecDeque};

/// Round Robin scheduler with configurable time quantum
pub struct RoundRobin {
    quantum: i32,
}

impl RoundRobin {
    /// Create a new Round Robin scheduler with the given time quantum
    pub fn new(quantum: i32) -> Self {
        Self { quantum }
    }
}

impl Scheduler for RoundRobin {
    fn schedule(&self, processes: &[Process]) -> SchedulingResult {
        // TODO: Implement Round Robin scheduling
        // Steps:
        // 1. Use a ready queue to manage processes
        // 2. Execute each process for at most `quantum` time units
        // 3. If process not complete, move to back of queue
        // 4. Continue until all processes complete

        let mut timeline = Vec::new();
        let mut start_times = HashMap::new();
        let mut end_times = HashMap::new();
        let mut current_time = 0;

        // Track remaining burst time for each process
        let mut remaining: HashMap<String, i32> =
            processes.iter().map(|p| (p.id.clone(), p.burst)).collect();

        let mut ready_queue: VecDeque<Process> = VecDeque::new();
        let mut sorted_processes = processes.to_vec();
        sorted_processes.sort_by_key(|p| p.arrival);

        let mut process_index = 0;

        while !remaining.values().all(|&r| r == 0) || !ready_queue.is_empty() {
            // Add newly arrived processes to ready queue
            while process_index < sorted_processes.len()
                && sorted_processes[process_index].arrival <= current_time
            {
                ready_queue.push_back(sorted_processes[process_index].clone());
                process_index += 1;
            }

            if let Some(process) = ready_queue.pop_front() {
                start_times.entry(process.id.clone()).or_insert(current_time);

                let exec_time = self.quantum.min(*remaining.get(&process.id).unwrap());

                for _ in 0..exec_time {
                    timeline.push(process.id.clone());
                }

                current_time += exec_time;
                *remaining.get_mut(&process.id).unwrap() -= exec_time;

                // Add newly arrived processes before re-queueing current process
                while process_index < sorted_processes.len()
                    && sorted_processes[process_index].arrival <= current_time
                {
                    ready_queue.push_back(sorted_processes[process_index].clone());
                    process_index += 1;
                }

                if *remaining.get(&process.id).unwrap() > 0 {
                    ready_queue.push_back(process);
                } else {
                    end_times.insert(process.id.clone(), current_time);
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
        "Round Robin"
    }
}

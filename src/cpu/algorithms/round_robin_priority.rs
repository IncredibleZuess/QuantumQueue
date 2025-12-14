//! Round Robin with Priority Scheduler

use crate::cpu::algorithms::Scheduler;
use crate::cpu::models::{Process, SchedulingResult};
use std::collections::HashMap;

/// Round Robin with Priority scheduler
pub struct RoundRobinPriority {
    quantum: i32,
}

impl RoundRobinPriority {
    /// Create a new Round Robin with Priority scheduler
    pub fn new(quantum: i32) -> Self {
        Self { quantum }
    }
}

impl Scheduler for RoundRobinPriority {
    fn schedule(&self, processes: &[Process]) -> SchedulingResult {
        use std::collections::VecDeque;

        let mut timeline = Vec::new();
        let mut start_times = HashMap::new();
        let mut end_times = HashMap::new();
        let mut current_time = 0;

        let mut remaining: HashMap<String, i32> =
            processes.iter().map(|p| (p.id.clone(), p.burst)).collect();

        // Create priority queues
        let mut queues: HashMap<i32, VecDeque<Process>> = HashMap::new();
        let mut sorted = processes.to_vec();
        sorted.sort_by_key(|p| p.arrival);
        let mut process_index = 0;

        while remaining.values().any(|&r| r > 0) || !queues.is_empty() {
            // Add newly arrived processes to their priority queues
            while process_index < sorted.len()
                && sorted[process_index].arrival <= current_time
            {
                let p = sorted[process_index].clone();
                queues.entry(p.priority).or_insert_with(VecDeque::new).push_back(p);
                process_index += 1;
            }

            // Get highest priority non-empty queue
            if let Some(&max_priority) = queues.keys().max() {
                let queue = queues.get_mut(&max_priority).unwrap();
                
                if let Some(process) = queue.pop_front() {
                    start_times.entry(process.id.clone()).or_insert(current_time);

                    let exec_time = self.quantum.min(*remaining.get(&process.id).unwrap());

                    for _ in 0..exec_time {
                        timeline.push(process.id.clone());
                    }

                    current_time += exec_time;
                    *remaining.get_mut(&process.id).unwrap() -= exec_time;

                    // Add newly arrived processes
                    while process_index < sorted.len()
                        && sorted[process_index].arrival <= current_time
                    {
                        let p = sorted[process_index].clone();
                        queues.entry(p.priority).or_insert_with(VecDeque::new).push_back(p);
                        process_index += 1;
                    }

                    if *remaining.get(&process.id).unwrap() > 0 {
                        queues.entry(process.priority).or_insert_with(VecDeque::new).push_back(process);
                    } else {
                        end_times.insert(process.id.clone(), current_time);
                    }
                } else {
                    queues.remove(&max_priority);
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
        "Round Robin with Priority"
    }
}

//! CPU Scheduling Data Models
//!
//! This module defines the core data structures used in CPU scheduling algorithms.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents a process in CPU scheduling
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Process {
    /// Unique identifier for the process (e.g., 'A', 'B', 'C')
    pub id: String,
    /// Priority level (higher number = higher priority)
    pub priority: i32,
    /// Arrival time when process enters the system
    pub arrival: i32,
    /// CPU burst time required by the process
    pub burst: i32,
}

impl Process {
    /// Create a new process
    pub fn new(id: String, priority: i32, arrival: i32, burst: i32) -> Self {
        Self {
            id,
            priority,
            arrival,
            burst,
        }
    }
}

impl fmt::Display for Process {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Process {}: Priority={}, Arrival={}, Burst={}",
            self.id, self.priority, self.arrival, self.burst
        )
    }
}

/// Metrics for a scheduled process
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProcessMetrics {
    /// Process ID
    pub process_id: String,
    /// Waiting time
    pub waiting_time: i32,
    /// Turnaround time
    pub turnaround_time: i32,
    /// Response time (time until first execution)
    pub response_time: i32,
    /// Completion time
    pub completion_time: i32,
}

impl ProcessMetrics {
    /// Create new process metrics
    pub fn new(
        process_id: String,
        waiting_time: i32,
        turnaround_time: i32,
        response_time: i32,
        completion_time: i32,
    ) -> Self {
        Self {
            process_id,
            waiting_time,
            turnaround_time,
            response_time,
            completion_time,
        }
    }
}

/// Result of a scheduling algorithm execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulingResult {
    /// Algorithm name
    pub algorithm_name: String,
    /// Execution timeline showing which process runs at each time unit
    pub timeline: Vec<String>,
    /// Metrics for each process
    pub metrics: Vec<ProcessMetrics>,
    /// Average waiting time
    pub avg_waiting_time: f64,
    /// Average turnaround time
    pub avg_turnaround_time: f64,
    /// Average response time
    pub avg_response_time: f64,
    /// Total execution time
    pub total_time: i32,
}

impl SchedulingResult {
    /// Create a new scheduling result
    pub fn new(
        algorithm_name: String,
        timeline: Vec<String>,
        metrics: Vec<ProcessMetrics>,
    ) -> Self {
        let avg_waiting_time = metrics.iter().map(|m| m.waiting_time as f64).sum::<f64>()
            / metrics.len() as f64;
        let avg_turnaround_time = metrics
            .iter()
            .map(|m| m.turnaround_time as f64)
            .sum::<f64>()
            / metrics.len() as f64;
        let avg_response_time = metrics.iter().map(|m| m.response_time as f64).sum::<f64>()
            / metrics.len() as f64;
        let total_time = timeline.len() as i32;

        Self {
            algorithm_name,
            timeline,
            metrics,
            avg_waiting_time,
            avg_turnaround_time,
            avg_response_time,
            total_time,
        }
    }
}

impl fmt::Display for SchedulingResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Algorithm: {}", self.algorithm_name)?;
        writeln!(f, "Total Time: {}", self.total_time)?;
        writeln!(f, "Average Waiting Time: {:.2}", self.avg_waiting_time)?;
        writeln!(
            f,
            "Average Turnaround Time: {:.2}",
            self.avg_turnaround_time
        )?;
        writeln!(f, "Average Response Time: {:.2}", self.avg_response_time)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_creation() {
        let process = Process::new("A".to_string(), 1, 0, 5);
        assert_eq!(process.id, "A");
        assert_eq!(process.priority, 1);
        assert_eq!(process.arrival, 0);
        assert_eq!(process.burst, 5);
    }

    #[test]
    fn test_scheduling_result_averages() {
        let metrics = vec![
            ProcessMetrics::new("A".to_string(), 0, 5, 0, 5),
            ProcessMetrics::new("B".to_string(), 5, 10, 5, 10),
        ];
        let result =
            SchedulingResult::new("Test".to_string(), vec!["A".to_string(); 10], metrics);

        assert_eq!(result.avg_waiting_time, 2.5);
        assert_eq!(result.avg_turnaround_time, 7.5);
        assert_eq!(result.avg_response_time, 2.5);
    }
}

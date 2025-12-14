//! CPU Scheduling Utilities
//!
//! Utility functions for CPU scheduling, including process generation.

use crate::cpu::models::Process;
use rand::Rng;

/// Generate random processes for testing/practice
pub fn generate_random_processes(count: usize, max_arrival: i32, max_burst: i32) -> Vec<Process> {
    let mut rng = rand::thread_rng();
    let mut processes = Vec::new();

    for i in 0..count {
        let id = char::from(b'A' + (i as u8)).to_string();
        let priority = rng.gen_range(1..=10);
        let arrival = rng.gen_range(0..=max_arrival);
        let burst = rng.gen_range(1..=max_burst);

        processes.push(Process::new(id, priority, arrival, burst));
    }

    processes
}

/// Validate a list of processes
pub fn validate_processes(processes: &[Process]) -> Result<(), String> {
    if processes.is_empty() {
        return Err("Process list is empty".to_string());
    }

    for process in processes {
        if process.burst <= 0 {
            return Err(format!("Process {} has invalid burst time", process.id));
        }
        if process.arrival < 0 {
            return Err(format!("Process {} has invalid arrival time", process.id));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_random_processes() {
        let processes = generate_random_processes(5, 10, 20);
        assert_eq!(processes.len(), 5);
        for process in processes {
            assert!(process.arrival >= 0 && process.arrival <= 10);
            assert!(process.burst >= 1 && process.burst <= 20);
        }
    }

    #[test]
    fn test_validate_processes() {
        let valid = vec![Process::new("A".to_string(), 1, 0, 5)];
        assert!(validate_processes(&valid).is_ok());

        let invalid_burst = vec![Process::new("A".to_string(), 1, 0, -1)];
        assert!(validate_processes(&invalid_burst).is_err());

        let empty: Vec<Process> = vec![];
        assert!(validate_processes(&empty).is_err());
    }
}

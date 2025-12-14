//! CPU Scheduling Algorithms
//!
//! This module contains implementations of various CPU scheduling algorithms.

mod base;
mod fcfs;
mod fcfs_priority;
mod round_robin;
mod round_robin_priority;
mod sjf;
mod sjf_priority;
mod srt;

pub use base::Scheduler;

pub use fcfs::FCFS;
pub use fcfs_priority::FCFSPriority;
pub use round_robin::RoundRobin;
pub use round_robin_priority::RoundRobinPriority;
pub use sjf::SJF;
pub use sjf_priority::SJFPriority;
pub use srt::SRT;

/// Enum representing all available scheduler types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchedulerType {
    FCFS,
    FCFSPriority,
    RoundRobin,
    RoundRobinPriority,
    SJF,
    SJFPriority,
    SRT,
}

impl SchedulerType {
    /// Get the name of the scheduler
    pub fn name(&self) -> &str {
        match self {
            SchedulerType::FCFS => "First Come First Served",
            SchedulerType::FCFSPriority => "FCFS with Priority",
            SchedulerType::RoundRobin => "Round Robin",
            SchedulerType::RoundRobinPriority => "Round Robin with Priority",
            SchedulerType::SJF => "Shortest Job First",
            SchedulerType::SJFPriority => "SJF with Priority",
            SchedulerType::SRT => "Shortest Remaining Time",
        }
    }

    /// Create a scheduler instance for this type
    pub fn create(&self, quantum: Option<i32>) -> Box<dyn Scheduler> {
        match self {
            SchedulerType::FCFS => Box::new(FCFS),
            SchedulerType::FCFSPriority => Box::new(FCFSPriority),
            SchedulerType::RoundRobin => Box::new(RoundRobin::new(quantum.unwrap_or(2))),
            SchedulerType::RoundRobinPriority => {
                Box::new(RoundRobinPriority::new(quantum.unwrap_or(2)))
            }
            SchedulerType::SJF => Box::new(SJF),
            SchedulerType::SJFPriority => Box::new(SJFPriority),
            SchedulerType::SRT => Box::new(SRT),
        }
    }

    /// Get all available scheduler types
    pub fn all() -> Vec<SchedulerType> {
        vec![
            SchedulerType::FCFS,
            SchedulerType::FCFSPriority,
            SchedulerType::RoundRobin,
            SchedulerType::RoundRobinPriority,
            SchedulerType::SJF,
            SchedulerType::SJFPriority,
            SchedulerType::SRT,
        ]
    }
}

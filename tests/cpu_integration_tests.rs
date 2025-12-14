//! Integration tests for CPU scheduling algorithms

use quantum_queue::cpu::{algorithms::SchedulerType, models::Process};

#[test]
fn test_all_schedulers_basic() {
    let processes = vec![
        Process::new("A".to_string(), 1, 0, 5),
        Process::new("B".to_string(), 2, 2, 3),
        Process::new("C".to_string(), 1, 4, 4),
    ];

    for algo_type in SchedulerType::all() {
        let scheduler = algo_type.create(Some(2));
        let result = scheduler.schedule(&processes);

        assert_eq!(result.metrics.len(), 3);
        assert!(result.total_time > 0);
        assert!(!result.timeline.is_empty());

        println!("Algorithm: {}", result.algorithm_name);
        println!("  Total Time: {}", result.total_time);
        println!("  Avg Wait: {:.2}", result.avg_waiting_time);
    }
}

#[test]
fn test_empty_process_list() {
    let processes: Vec<Process> = vec![];
    let scheduler = SchedulerType::FCFS.create(None);

    // Should handle empty gracefully
    let result = scheduler.schedule(&processes);
    assert_eq!(result.metrics.len(), 0);
}

#[test]
fn test_single_process() {
    let processes = vec![Process::new("A".to_string(), 1, 0, 10)];

    for algo_type in SchedulerType::all() {
        let scheduler = algo_type.create(Some(2));
        let result = scheduler.schedule(&processes);

        assert_eq!(result.metrics.len(), 1);
        assert_eq!(result.metrics[0].waiting_time, 0);
        assert_eq!(result.metrics[0].turnaround_time, 10);
    }
}

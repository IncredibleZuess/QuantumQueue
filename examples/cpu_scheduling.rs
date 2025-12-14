//! Example demonstrating CPU scheduling algorithms
//!
//! Run with: cargo run --example cpu_scheduling

use quantum_queue::cpu::{algorithms::SchedulerType, models::Process};

fn main() {
    println!("=== CPU Scheduling Algorithms Demo ===\n");

    // Create sample processes
    let processes = vec![
        Process::new("P1".to_string(), 2, 0, 5),
        Process::new("P2".to_string(), 1, 1, 3),
        Process::new("P3".to_string(), 3, 2, 8),
        Process::new("P4".to_string(), 2, 3, 6),
    ];

    println!("Processes:");
    for p in &processes {
        println!("  {} - Priority: {}, Arrival: {}, Burst: {}", 
            p.id, p.priority, p.arrival, p.burst);
    }
    println!();

    // Test all algorithms
    for algo_type in SchedulerType::all() {
        let scheduler = algo_type.create(Some(2)); // quantum = 2 for RR
        let result = scheduler.schedule(&processes);

        println!("Algorithm: {}", result.algorithm_name);
        println!("  Total Time: {}", result.total_time);
        println!("  Avg Waiting Time: {:.2}", result.avg_waiting_time);
        println!("  Avg Turnaround Time: {:.2}", result.avg_turnaround_time);
        println!("  Avg Response Time: {:.2}", result.avg_response_time);
        
        // Show first 20 time units of timeline
        print!("  Timeline: ");
        for (i, pid) in result.timeline.iter().take(20).enumerate() {
            if i > 0 && i % 10 == 0 {
                print!("\n            ");
            }
            print!("{}:{} ", i, pid);
        }
        if result.timeline.len() > 20 {
            print!("... ({} more)", result.timeline.len() - 20);
        }
        println!("\n");
    }
}

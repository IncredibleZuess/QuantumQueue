//! Benchmark comparing all CPU scheduling algorithms
//!
//! Run with: cargo run --example benchmark --release

use quantum_queue::cpu::{algorithms::SchedulerType, utils};
use std::time::Instant;

fn main() {
    println!("=== CPU Scheduling Algorithms Benchmark ===\n");

    let test_cases = vec![
        (5, 10, 20, "Small (5 processes)"),
        (20, 50, 100, "Medium (20 processes)"),
        (50, 100, 200, "Large (50 processes)"),
    ];

    for (count, max_arrival, max_burst, label) in test_cases {
        println!("Test Case: {}", label);
        let processes = utils::generate_random_processes(count, max_arrival, max_burst);

        for algo_type in SchedulerType::all() {
            let scheduler = algo_type.create(Some(5));
            
            let start = Instant::now();
            let result = scheduler.schedule(&processes);
            let duration = start.elapsed();

            println!("  {:25} - {:.2}ms  (avg wait: {:.1}, total time: {})",
                algo_type.name(),
                duration.as_micros() as f64 / 1000.0,
                result.avg_waiting_time,
                result.total_time
            );
        }
        println!();
    }
}

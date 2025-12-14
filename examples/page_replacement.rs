//! Example demonstrating Page Replacement algorithms
//!
//! Run with: cargo run --example page_replacement

use quantum_queue::pra::algorithms::ReplacerType;

fn main() {
    println!("=== Page Replacement Algorithms Demo ===\n");

    let reference_string = vec![7, 0, 1, 2, 0, 3, 0, 4, 2, 3, 0, 3, 2, 1, 2, 0, 1, 7, 0, 1];
    let num_frames = 3;

    println!("Reference String: {:?}", reference_string);
    println!("Number of Frames: {}\n", num_frames);

    // Test all algorithms
    for algo_type in ReplacerType::all() {
        let replacer = algo_type.create();
        let result = replacer.replace(&reference_string, num_frames);

        println!("Algorithm: {}", result.algorithm_name);
        println!("  Page Faults: {}", result.page_faults);
        println!("  Page Hits: {}", result.page_hits);
        println!("  Fault Rate: {:.2}%", result.fault_rate);
        println!("  Hit Rate: {:.2}%", result.hit_rate);
        
        // Show frame state at key steps
        println!("  Sample steps:");
        for step in result.steps.iter().take(10) {
            let frames_str: Vec<String> = step.frames.iter()
                .map(|f| f.map_or("-".to_string(), |p| p.to_string()))
                .collect();
            println!("    Step {}: Page {} -> [{}] {}", 
                step.step, step.page, frames_str.join("|"),
                if step.page_fault { "FAULT" } else { "HIT" });
        }
        if result.steps.len() > 10 {
            println!("    ... ({} more steps)", result.steps.len() - 10);
        }
        println!();
    }

    // Compare algorithms
    println!("\n=== Algorithm Comparison ===");
    let all_types = ReplacerType::all();
    let mut results: Vec<_> = all_types
        .iter()
        .map(|algo_type| {
            let replacer = algo_type.create();
            let result = replacer.replace(&reference_string, num_frames);
            (algo_type.name(), result.page_faults, result.fault_rate)
        })
        .collect();

    results.sort_by(|a, b| a.1.cmp(&b.1));

    for (name, faults, rate) in results {
        println!("{:25} - {} faults ({:.1}%)", name, faults, rate);
    }
}

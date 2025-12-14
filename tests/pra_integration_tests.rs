//! Integration tests for Page Replacement algorithms

use quantum_queue::pra::algorithms::ReplacerType;

#[test]
fn test_all_replacers_basic() {
    let reference_string = vec![1, 2, 3, 4, 1, 2, 5, 1, 2, 3, 4, 5];
    let num_frames = 3;

    for algo_type in ReplacerType::all() {
        let replacer = algo_type.create();
        let result = replacer.replace(&reference_string, num_frames);

        assert_eq!(result.reference_string.len(), reference_string.len());
        assert!(result.page_faults > 0);
        assert_eq!(result.page_hits + result.page_faults, reference_string.len() as i32);

        println!("Algorithm: {}", result.algorithm_name);
        println!("  Page Faults: {}", result.page_faults);
        println!("  Fault Rate: {:.2}%", result.fault_rate);
    }
}

#[test]
fn test_optimal_is_best() {
    let reference_string = vec![7, 0, 1, 2, 0, 3, 0, 4, 2, 3, 0, 3, 2];
    let num_frames = 3;

    let mut fault_counts = Vec::new();

    for algo_type in ReplacerType::all() {
        let replacer = algo_type.create();
        let result = replacer.replace(&reference_string, num_frames);
        fault_counts.push((algo_type, result.page_faults));
    }

    let optimal_faults = fault_counts
        .iter()
        .find(|(t, _)| matches!(t, ReplacerType::Optimal))
        .map(|(_, f)| *f)
        .unwrap();

    // Optimal should have <= faults than any other algorithm
    for (algo_type, faults) in fault_counts {
        if !matches!(algo_type, ReplacerType::Optimal) {
            assert!(
                optimal_faults <= faults,
                "Optimal ({}) should be <= {} ({})",
                optimal_faults,
                faults,
                algo_type.name()
            );
        }
    }
}

#[test]
fn test_empty_reference_string() {
    let reference_string: Vec<i32> = vec![];
    let num_frames = 3;

    let replacer = ReplacerType::FIFO.create();
    let result = replacer.replace(&reference_string, num_frames);

    assert_eq!(result.page_faults, 0);
    assert_eq!(result.page_hits, 0);
}

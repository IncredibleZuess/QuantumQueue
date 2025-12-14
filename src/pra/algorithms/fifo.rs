//! FIFO Page Replacement Algorithm

use crate::pra::algorithms::PageReplacer;
use crate::pra::models::{PageResult, PageStep};
use std::collections::VecDeque;

/// First In First Out page replacement algorithm
pub struct FIFO;

impl PageReplacer for FIFO {
    fn replace(&self, reference_string: &[i32], num_frames: usize) -> PageResult {
        // TODO: Implement FIFO page replacement
        // Steps:
        // 1. Maintain a queue of pages in memory
        // 2. When a page fault occurs and memory is full, replace the oldest page
        // 3. Track all steps and page faults

        let mut frames: Vec<Option<i32>> = vec![None; num_frames];
        let mut queue: VecDeque<i32> = VecDeque::new();
        let mut steps = Vec::new();

        for (step_num, &page) in reference_string.iter().enumerate() {
            let page_fault = !frames.contains(&Some(page));

            let mut replaced_page = None;

            if page_fault {
                if let Some(empty_idx) = frames.iter().position(|f| f.is_none()) {
                    // Found empty frame
                    frames[empty_idx] = Some(page);
                    queue.push_back(page);
                } else if !queue.is_empty() {
                    // Need to replace a page
                    let victim = queue.pop_front().unwrap();
                    replaced_page = Some(victim);

                    if let Some(idx) = frames.iter().position(|&f| f == Some(victim)) {
                        frames[idx] = Some(page);
                    }
                    queue.push_back(page);
                }
            }

            steps.push(PageStep {
                step: step_num as i32,
                page,
                frames: frames.clone(),
                page_fault,
                replaced_page,
            });
        }

        PageResult::new(
            self.name().to_string(),
            reference_string.to_vec(),
            num_frames,
            steps,
        )
    }

    fn name(&self) -> &str {
        "First In First Out (FIFO)"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fifo_basic() {
        let reference_string = vec![1, 2, 3, 4, 1, 2, 5];
        let replacer = FIFO;
        let result = replacer.replace(&reference_string, 3);

        assert_eq!(result.algorithm_name, "First In First Out (FIFO)");
        assert!(result.page_faults > 0);
    }
}

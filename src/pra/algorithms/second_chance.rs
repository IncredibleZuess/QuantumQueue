//! Second Chance Page Replacement Algorithm

use crate::pra::algorithms::PageReplacer;
use crate::pra::models::{PageResult, PageStep};
use std::collections::VecDeque;

/// Second Chance page replacement algorithm (Enhanced FIFO)
pub struct SecondChance;

impl PageReplacer for SecondChance {
    fn replace(&self, reference_string: &[i32], num_frames: usize) -> PageResult {
        // TODO: Implement Second Chance algorithm
        // Steps:
        // 1. Similar to FIFO but with reference bits
        // 2. Give pages a "second chance" if reference bit is set
        // 3. Clear reference bit and move to end of queue

        let mut frames: Vec<Option<i32>> = vec![None; num_frames];
        let mut reference_bits: Vec<bool> = vec![false; num_frames];
        let mut queue: VecDeque<usize> = VecDeque::new();
        let mut steps = Vec::new();

        for (step_num, &page) in reference_string.iter().enumerate() {
            let page_fault = !frames.contains(&Some(page));
            let mut replaced_page = None;

            if page_fault {
                if let Some(empty_idx) = frames.iter().position(|f| f.is_none()) {
                    frames[empty_idx] = Some(page);
                    reference_bits[empty_idx] = true;
                    queue.push_back(empty_idx);
                } else {
                    // Find victim using second chance
                    loop {
                        if let Some(candidate_idx) = queue.pop_front() {
                            if reference_bits[candidate_idx] {
                                // Give second chance
                                reference_bits[candidate_idx] = false;
                                queue.push_back(candidate_idx);
                            } else {
                                // Replace this page
                                replaced_page = frames[candidate_idx];
                                frames[candidate_idx] = Some(page);
                                reference_bits[candidate_idx] = true;
                                queue.push_back(candidate_idx);
                                break;
                            }
                        }
                    }
                }
            } else {
                // Set reference bit for accessed page
                if let Some(idx) = frames.iter().position(|&f| f == Some(page)) {
                    reference_bits[idx] = true;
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
        "Second Chance Algorithm"
    }
}

//! Clock Page Replacement Algorithm

use crate::pra::algorithms::PageReplacer;
use crate::pra::models::{PageResult, PageStep};

/// Clock page replacement algorithm
pub struct Clock;

impl PageReplacer for Clock {
    fn replace(&self, reference_string: &[i32], num_frames: usize) -> PageResult {
        // TODO: Implement Clock algorithm
        // Steps:
        // 1. Maintain reference bits for each frame
        // 2. Use circular pointer (clock hand)
        // 3. On page fault, search for page with reference bit = 0
        // 4. Clear reference bits as clock hand passes

        let mut frames: Vec<Option<i32>> = vec![None; num_frames];
        let mut reference_bits: Vec<bool> = vec![false; num_frames];
        let mut clock_hand = 0;
        let mut steps = Vec::new();

        for (step_num, &page) in reference_string.iter().enumerate() {
            let page_fault = !frames.contains(&Some(page));
            let mut replaced_page = None;

            if page_fault {
                if let Some(empty_idx) = frames.iter().position(|f| f.is_none()) {
                    frames[empty_idx] = Some(page);
                    reference_bits[empty_idx] = true;
                } else {
                    // Find victim using clock algorithm
                    loop {
                        if !reference_bits[clock_hand] {
                            replaced_page = frames[clock_hand];
                            frames[clock_hand] = Some(page);
                            reference_bits[clock_hand] = true;
                            clock_hand = (clock_hand + 1) % num_frames;
                            break;
                        }
                        reference_bits[clock_hand] = false;
                        clock_hand = (clock_hand + 1) % num_frames;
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
        "Clock Algorithm"
    }
}

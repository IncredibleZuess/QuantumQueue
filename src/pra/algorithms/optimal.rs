//! Optimal Page Replacement Algorithm

use crate::pra::algorithms::PageReplacer;
use crate::pra::models::{PageResult, PageStep};

/// Optimal page replacement algorithm (theoretical best)
pub struct Optimal;

impl PageReplacer for Optimal {
    fn replace(&self, reference_string: &[i32], num_frames: usize) -> PageResult {
        // TODO: Implement Optimal page replacement
        // Steps:
        // 1. Look ahead in the reference string
        // 2. Replace the page that will not be used for the longest time
        // 3. Track all steps and page faults

        let mut frames: Vec<Option<i32>> = vec![None; num_frames];
        let mut steps = Vec::new();

        for (step_num, &page) in reference_string.iter().enumerate() {
            let page_fault = !frames.contains(&Some(page));
            let mut replaced_page = None;

            if page_fault {
                if let Some(empty_idx) = frames.iter().position(|f| f.is_none()) {
                    frames[empty_idx] = Some(page);
                } else {
                    // Find page that will be used furthest in the future
                    let mut victim_idx = 0;
                    let mut max_distance = -1i32;

                    for (idx, &frame_page) in frames.iter().enumerate() {
                        if let Some(p) = frame_page {
                            // Find next occurrence of this page
                            let next_use = reference_string[step_num + 1..]
                                .iter()
                                .position(|&x| x == p);

                            let distance = next_use.map_or(i32::MAX, |d| d as i32);

                            if distance > max_distance {
                                max_distance = distance;
                                victim_idx = idx;
                            }
                        }
                    }

                    replaced_page = frames[victim_idx];
                    frames[victim_idx] = Some(page);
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
        "Optimal Page Replacement"
    }
}

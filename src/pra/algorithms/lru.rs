//! LRU Page Replacement Algorithm

use crate::pra::algorithms::PageReplacer;
use crate::pra::models::{PageResult, PageStep};
use std::collections::HashMap;

/// Least Recently Used page replacement algorithm
pub struct LRU;

impl PageReplacer for LRU {
    fn replace(&self, reference_string: &[i32], num_frames: usize) -> PageResult {
        // TODO: Implement LRU page replacement
        // Steps:
        // 1. Track last access time for each page
        // 2. When a page fault occurs, replace the least recently used page
        // 3. Track all steps and page faults

        let mut frames: Vec<Option<i32>> = vec![None; num_frames];
        let mut last_used: HashMap<i32, i32> = HashMap::new();
        let mut steps = Vec::new();

        for (step_num, &page) in reference_string.iter().enumerate() {
            let page_fault = !frames.contains(&Some(page));
            let mut replaced_page = None;

            last_used.insert(page, step_num as i32);

            if page_fault {
                if let Some(empty_idx) = frames.iter().position(|f| f.is_none()) {
                    frames[empty_idx] = Some(page);
                } else {
                    // Find LRU page
                    let victim = frames
                        .iter()
                        .filter_map(|&f| f)
                        .min_by_key(|&p| last_used.get(&p).copied().unwrap_or(0))
                        .unwrap();

                    replaced_page = Some(victim);

                    if let Some(idx) = frames.iter().position(|&f| f == Some(victim)) {
                        frames[idx] = Some(page);
                    }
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
        "Least Recently Used (LRU)"
    }
}

//! Page Replacement Algorithm Data Models

use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents a memory frame in page replacement
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Frame {
    /// Frame identifier
    pub frame_id: String,
    /// Time when the page was loaded
    pub load_time: i32,
    /// Current page stored in this frame (None if empty)
    pub page: Option<i32>,
    /// Reference bit (for clock algorithm)
    pub reference_bit: bool,
    /// Last access time (for LRU)
    pub last_access: i32,
}

impl Frame {
    /// Create a new empty frame
    pub fn new(frame_id: String) -> Self {
        Self {
            frame_id,
            load_time: 0,
            page: None,
            reference_bit: false,
            last_access: 0,
        }
    }

    /// Create a frame with a page
    pub fn with_page(frame_id: String, page: i32, load_time: i32) -> Self {
        Self {
            frame_id,
            load_time,
            page: Some(page),
            reference_bit: true,
            last_access: load_time,
        }
    }

    /// Check if frame is empty
    pub fn is_empty(&self) -> bool {
        self.page.is_none()
    }

    /// Load a page into this frame
    pub fn load(&mut self, page: i32, time: i32) {
        self.page = Some(page);
        self.load_time = time;
        self.reference_bit = true;
        self.last_access = time;
    }
}

impl fmt::Display for Frame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(page) = self.page {
            write!(f, "Frame {}: Page {}", self.frame_id, page)
        } else {
            write!(f, "Frame {}: Empty", self.frame_id)
        }
    }
}

/// Step in page replacement execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageStep {
    /// Time/step number
    pub step: i32,
    /// Page being referenced
    pub page: i32,
    /// Current state of all frames
    pub frames: Vec<Option<i32>>,
    /// Whether a page fault occurred
    pub page_fault: bool,
    /// Page that was replaced (if any)
    pub replaced_page: Option<i32>,
}

/// Result of a page replacement algorithm execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageResult {
    /// Algorithm name
    pub algorithm_name: String,
    /// Reference string (sequence of page references)
    pub reference_string: Vec<i32>,
    /// Number of frames available
    pub num_frames: usize,
    /// Steps showing the execution
    pub steps: Vec<PageStep>,
    /// Total number of page faults
    pub page_faults: i32,
    /// Page fault rate
    pub fault_rate: f64,
    /// Page hit count
    pub page_hits: i32,
    /// Page hit rate
    pub hit_rate: f64,
}

impl PageResult {
    /// Create a new page result
    pub fn new(
        algorithm_name: String,
        reference_string: Vec<i32>,
        num_frames: usize,
        steps: Vec<PageStep>,
    ) -> Self {
        let page_faults = steps.iter().filter(|s| s.page_fault).count() as i32;
        let total_refs = reference_string.len() as i32;
        let page_hits = total_refs - page_faults;
        let fault_rate = (page_faults as f64) / (total_refs as f64) * 100.0;
        let hit_rate = (page_hits as f64) / (total_refs as f64) * 100.0;

        Self {
            algorithm_name,
            reference_string,
            num_frames,
            steps,
            page_faults,
            fault_rate,
            page_hits,
            hit_rate,
        }
    }
}

impl fmt::Display for PageResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Algorithm: {}", self.algorithm_name)?;
        writeln!(f, "Number of Frames: {}", self.num_frames)?;
        writeln!(f, "Total References: {}", self.reference_string.len())?;
        writeln!(f, "Page Faults: {}", self.page_faults)?;
        writeln!(f, "Page Hits: {}", self.page_hits)?;
        writeln!(f, "Fault Rate: {:.2}%", self.fault_rate)?;
        writeln!(f, "Hit Rate: {:.2}%", self.hit_rate)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_creation() {
        let frame = Frame::new("F1".to_string());
        assert!(frame.is_empty());
        assert_eq!(frame.frame_id, "F1");
    }

    #[test]
    fn test_frame_load() {
        let mut frame = Frame::new("F1".to_string());
        frame.load(5, 10);
        assert!(!frame.is_empty());
        assert_eq!(frame.page, Some(5));
        assert_eq!(frame.load_time, 10);
    }

    #[test]
    fn test_page_result_calculations() {
        let steps = vec![
            PageStep {
                step: 0,
                page: 1,
                frames: vec![Some(1)],
                page_fault: true,
                replaced_page: None,
            },
            PageStep {
                step: 1,
                page: 1,
                frames: vec![Some(1)],
                page_fault: false,
                replaced_page: None,
            },
        ];

        let result = PageResult::new("Test".to_string(), vec![1, 1], 1, steps);
        assert_eq!(result.page_faults, 1);
        assert_eq!(result.page_hits, 1);
        assert_eq!(result.fault_rate, 50.0);
        assert_eq!(result.hit_rate, 50.0);
    }
}

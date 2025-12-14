//! Page Replacement Algorithms
//!
//! This module contains implementations of various page replacement algorithms.

mod base;
mod fifo;
mod lru;
mod optimal;
mod clock;
mod second_chance;

pub use base::PageReplacer;

pub use fifo::FIFO;
pub use lru::LRU;
pub use optimal::Optimal;
pub use clock::Clock;
pub use second_chance::SecondChance;

/// Enum representing all available page replacer types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplacerType {
    FIFO,
    LRU,
    Optimal,
    Clock,
    SecondChance,
}

impl ReplacerType {
    /// Get the name of the replacer
    pub fn name(&self) -> &str {
        match self {
            ReplacerType::FIFO => "First In First Out (FIFO)",
            ReplacerType::LRU => "Least Recently Used (LRU)",
            ReplacerType::Optimal => "Optimal Page Replacement",
            ReplacerType::Clock => "Clock Algorithm",
            ReplacerType::SecondChance => "Second Chance Algorithm",
        }
    }

    /// Create a replacer instance for this type
    pub fn create(&self) -> Box<dyn PageReplacer> {
        match self {
            ReplacerType::FIFO => Box::new(FIFO),
            ReplacerType::LRU => Box::new(LRU),
            ReplacerType::Optimal => Box::new(Optimal),
            ReplacerType::Clock => Box::new(Clock),
            ReplacerType::SecondChance => Box::new(SecondChance),
        }
    }

    /// Get all available replacer types
    pub fn all() -> Vec<ReplacerType> {
        vec![
            ReplacerType::FIFO,
            ReplacerType::LRU,
            ReplacerType::Optimal,
            ReplacerType::Clock,
            ReplacerType::SecondChance,
        ]
    }
}

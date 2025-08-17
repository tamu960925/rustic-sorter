#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SortStats {
    pub comparisons: usize,
    pub swaps: usize,
}

pub mod algorithms;

// Re-export common API at crate root
pub use algorithms::bubble::bubble_sort;

# rustic-sorter

A small, memory-safe Rust library of sorting algorithms with instrumentation. All sorters are generic over `T: Ord` and return `SortStats` that record the number of element comparisons and swaps performed. Built using a test-driven development (TDD) approach.

## Features
- Safe: no `unsafe` code.
- Generic: works on any `&mut [T]` where `T: Ord`.
- Instrumented: returns `SortStats { comparisons, swaps }` for analysis/education.
- Stable bubble sort: equal elements keep their relative order.

## Installation
This crate isn’t published yet. Use a path dependency while developing locally:

```toml
# In your project's Cargo.toml
[dependencies]
rustic-sorter = { path = "../rustic-sorter" }
```

When published, you’ll be able to use:

```toml
[dependencies]
rustic-sorter = "0.1"
```

## Quick Start
```rust
use rustic_sorter::{bubble_sort, SortStats};

fn main() {
    let mut data = vec![4, 2, 1, 3];
    let stats: SortStats = bubble_sort(&mut data);
    assert_eq!(data, vec![1, 2, 3, 4]);
    println!("comparisons: {}, swaps: {}", stats.comparisons, stats.swaps);
}
```

## API
- `struct SortStats { pub comparisons: usize, pub swaps: usize }`
- `fn bubble_sort<T: Ord>(slice: &mut [T]) -> SortStats`
  - In-place, stable sorting.
  - Early-exit optimization when the slice is already sorted.
  - Returns the number of comparisons and swaps performed.

## Generic Usage Example
```rust
use rustic_sorter::bubble_sort;
use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Item { key: i32, id: char }

impl Ord for Item {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}
impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let mut items = vec![
        Item { key: 2, id: 'a' },
        Item { key: 1, id: 'x' },
        Item { key: 2, id: 'b' },
        Item { key: 1, id: 'y' },
    ];
    bubble_sort(&mut items);

    // Stable: equal keys preserve original order
    let result: Vec<(i32, char)> = items.iter().map(|i| (i.key, i.id)).collect();
    assert_eq!(result, vec![(1, 'x'), (1, 'y'), (2, 'a'), (2, 'b')]);
}
```

## Development
- Requires a recent stable Rust (installed via `rustup`).
- Run the test suite: `cargo test`
- Style: idiomatic Rust, no `unsafe`.

## TDD Approach
- Start with a failing test that captures the desired behavior and statistics.
- Implement the minimal code to pass the test.
- Refactor while keeping tests green.

Current implementation includes Bubble Sort with comprehensive unit tests (correctness, edge cases, stability, and stats).

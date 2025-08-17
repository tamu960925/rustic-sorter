use crate::SortStats;

/// Bubble sort: sorts a mutable slice in-place and returns statistics.
pub fn bubble_sort<T: Ord>(slice: &mut [T]) -> SortStats {
    let mut stats = SortStats::default();
    let n = slice.len();
    if n < 2 {
        return stats;
    }

    for i in 0..n {
        let mut swapped = false;
        for j in 0..(n - 1 - i) {
            stats.comparisons += 1;
            if slice[j] > slice[j + 1] {
                slice.swap(j, j + 1);
                stats.swaps += 1;
                swapped = true;
            }
        }
        if !swapped {
            break;
        }
    }

    stats
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cmp::Ordering;

    #[test]
    fn sorts_small_vec() {
        let mut data = vec![4, 2, 1, 3];
        bubble_sort(&mut data);
        assert_eq!(data, vec![1, 2, 3, 4]);
    }

    #[test]
    fn sorts_empty_and_singleton() {
        let mut empty: Vec<i32> = vec![];
        let stats_empty = bubble_sort(&mut empty);
        assert_eq!(empty, vec![]);
        assert_eq!(stats_empty, SortStats { comparisons: 0, swaps: 0 });

        let mut single = vec![42];
        let stats_single = bubble_sort(&mut single);
        assert_eq!(single, vec![42]);
        assert_eq!(stats_single, SortStats { comparisons: 0, swaps: 0 });
    }

    #[test]
    fn already_sorted_counts_comparisons_no_swaps() {
        let mut data = vec![1, 2, 3, 4];
        let stats = bubble_sort(&mut data);
        assert_eq!(data, vec![1, 2, 3, 4]);
        assert_eq!(stats.comparisons, 3, "expected early-exit after first pass");
        assert_eq!(stats.swaps, 0);
    }

    #[test]
    fn reverse_sorted_counts_expected() {
        let mut data = vec![4, 3, 2, 1];
        let stats = bubble_sort(&mut data);
        assert_eq!(data, vec![1, 2, 3, 4]);
        // For n=4: comparisons = 3 + 2 + 1 = 6; swaps = 6
        assert_eq!(stats.comparisons, 6);
        assert_eq!(stats.swaps, 6);
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct Item {
        key: i32,
        id: char,
    }

    impl PartialOrd for Item {
        fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
            Some(self.key.cmp(&other.key))
        }
    }

    impl Ord for Item {
        fn cmp(&self, other: &Self) -> Ordering {
            self.key.cmp(&other.key)
        }
    }

    #[test]
    fn stability_is_preserved_for_equal_keys() {
        let mut data = vec![
            Item { key: 2, id: 'a' },
            Item { key: 1, id: 'x' },
            Item { key: 2, id: 'b' },
            Item { key: 1, id: 'y' },
        ];
        bubble_sort(&mut data);
        let ids_in_key_order: Vec<(i32, char)> = data.iter().map(|i| (i.key, i.id)).collect();
        assert_eq!(ids_in_key_order, vec![(1, 'x'), (1, 'y'), (2, 'a'), (2, 'b')]);
    }
}


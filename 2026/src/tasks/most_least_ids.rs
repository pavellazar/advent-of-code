use std::{
  cmp::Reverse,
  collections::{BinaryHeap, HashMap},
};

use crate::tasks::utils::read_file_u64_vec;

pub fn run() -> (u64, u64) {
  let inputs = read_file_u64_vec("./inputs/top_ids.txt").unwrap();
  tracing::info!("{}", inputs.len());

  let mut counts: HashMap<u64, usize> = HashMap::new();
  for item in inputs {
    *counts.entry(item).or_insert(0) += 1;
  }

  let mut top_heap: BinaryHeap<(usize, u64)> =
    counts.iter().map(|(&key, &count)| (count, key)).collect();

  let mut least_heap: BinaryHeap<Reverse<(usize, u64)>> = counts
    .iter()
    .map(|(&key, &count)| Reverse((count, key)))
    .collect();

  let top_3: Vec<u64> = (0..3)
    .filter_map(|_| top_heap.pop().map(|(_count, key)| key))
    .collect();

  let least_3: Vec<u64> = (0..3)
    .filter_map(|_| least_heap.pop().map(|Reverse((_count, key))| key))
    .collect();

  (top_3.iter().product(), least_3.iter().product())
}

use std::collections::HashMap;

use crate::tasks::utils::read_file_char_vec;

pub fn run() -> (usize, usize) {
  let inputs = read_file_char_vec("./inputs/robot_distance.txt").unwrap();
  let colors: Vec<char> = "roygbv".chars().collect();

  (
    distance(&inputs, &colors),
    longest_distance(&inputs, &colors),
  )
}

fn distance(inputs: &Vec<char>, colors: &Vec<char>) -> usize {
  let mut steps: usize = 0;
  let mut index: usize = 0;

  for &ch in inputs {
    loop {
      index = (index + 1) % colors.len();
      steps += 1;
      if colors[index] == ch {
        break;
      }
    }
  }
  steps
}

fn longest_distance(inputs: &Vec<char>, colors: &Vec<char>) -> usize {
  // let mut steps: usize = 0;
  let mut index: usize = 0;
  let mut counts = HashMap::<char, usize>::new();
  let mut steps = 0;

  for &ch in inputs {
    *counts.entry(ch).or_insert(0) += 1;
  }

  while counts.len() > 0 {
    let mut current_steps = colors.len();
    loop {
      let color = colors[index];

      if let Some(count) = counts.get_mut(&color) {
        if *count <= 1 {
          counts.remove(&color);
        } else {
          *count -= 1;
        }
        break;
      }

      if index == 0 {
        index = colors.len() - 1;
      } else {
        index -= 1;
      }

      current_steps -= 1;
    }

    steps += current_steps;
  }

  steps
}

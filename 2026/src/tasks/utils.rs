use std::{
  fs::{self, File},
  io::{self, BufRead},
  path::Path,
};

pub fn read_file_char_matrix(file_path: &str) -> io::Result<Vec<Vec<u8>>> {
  let mut matrix = Vec::new();

  let path = Path::new(file_path);
  let file = File::open(&path)?;
  let reader = io::BufReader::new(file);

  for line in reader.lines() {
    let line = line?;
    let row: Vec<u8> = line.into_bytes();
    matrix.push(row);
  }

  Ok(matrix)
}

pub fn read_file_u64_vec(file_path: &str) -> io::Result<Vec<u64>> {
  let content = fs::read_to_string(file_path)?;
  let vec = content
    .split_whitespace()
    .map(|s| s.parse::<u64>().unwrap())
    .collect();

  Ok(vec)
}

pub fn read_file_char_vec(file_path: &str) -> io::Result<Vec<char>> {
  let content = fs::read_to_string(file_path)?;
  let line = content.lines().next().unwrap_or("");
  Ok(line.chars().collect())
}

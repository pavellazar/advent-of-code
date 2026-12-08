use std::collections::VecDeque;

use super::utils::read_matrix_file_u8;

pub fn run() -> (usize, usize) {
  let map = read_matrix_file_u8("./inputs/garden_groups.txt").unwrap();
  run_data(&map)
}

fn run_data(map: &Vec<Vec<u8>>) -> (usize, usize) {
  let mut perimeter_score = 0;
  let mut sides_score = 0;
  let clusters = get_clusters(map);
  for cluster in clusters {
    let perimeter = calculate_perimeter(&map, &cluster);
    perimeter_score += cluster.len() * perimeter;
    let sides = calculate_sides(&cluster);
    sides_score += cluster.len() * sides;
  }
  (perimeter_score, sides_score)
}

fn calculate_sides(_cluster: &[(usize, usize)]) -> usize {
  0
}

fn get_clusters(map: &Vec<Vec<u8>>) -> Vec<Vec<(usize, usize)>> {
  let mut visited = vec![vec![false; map[0].len()]; map.len()];
  let mut clusters = Vec::new();

  for i in 0..map.len() {
    for j in 0..map[0].len() {
      if !visited[i][j] {
        let cluster = flood_fill(&map, &mut visited, i, j);
        if !cluster.is_empty() {
          clusters.push(cluster);
        }
      }
    }
  }

  clusters
}

fn flood_fill(
  map: &Vec<Vec<u8>>,
  visited: &mut Vec<Vec<bool>>,
  x: usize,
  y: usize,
) -> Vec<(usize, usize)> {
  let directions = [(0, 1), (1, 0), (0, -1), (-1, 0)];
  let mut queue = VecDeque::new();
  let mut cluster = Vec::new();
  let target_char = map[x][y];

  queue.push_back((x, y));
  visited[x][y] = true;

  while let Some((cx, cy)) = queue.pop_front() {
    cluster.push((cx, cy));

    for &(dx, dy) in &directions {
      let nx = cx as isize + dx;
      let ny = cy as isize + dy;

      if nx >= 0 && ny >= 0 && (nx as usize) < map.len() && (ny as usize) < map[0].len() {
        let nx = nx as usize;
        let ny = ny as usize;

        if !visited[nx][ny] && map[nx][ny] == target_char {
          visited[nx][ny] = true;
          queue.push_back((nx, ny));
        }
      }
    }
  }

  cluster
}

fn calculate_perimeter(map: &Vec<Vec<u8>>, cluster: &Vec<(usize, usize)>) -> usize {
  let directions = [(0, 1), (1, 0), (0, -1), (-1, 0)];
  let mut perimeter = 0;
  
  for &(x, y) in cluster {
    for &(dx, dy) in &directions {
      let nx = x as isize + dx;
      let ny = y as isize + dy;

      if nx < 0
        || ny < 0
        || nx as usize >= map.len()
        || ny as usize >= map[0].len()
        || map[nx as usize][ny as usize] != map[x][y]
      {
        perimeter += 1;
      }
    }
  }

  perimeter
}

#[cfg(test)]
mod tests {
  use super::get_clusters;
  use super::run;
  use super::run_data;

  #[test]
  fn test_run() {
    assert_eq!(run(), (1471452, 0));
  }

  #[test]
  fn test_run_data_single_cluster() {
    let map: Vec<Vec<u8>> = vec![vec![b'C', b'D'], vec![b'C', b'C'], vec![b'E', b'C']];
    assert_eq!(run_data(&map), (48, 0));
  }

  #[test]
  fn test_get_clusters() {
    let map: Vec<Vec<u8>> = vec![
      vec![b'A', b'A', b'A', b'A'],
      vec![b'B', b'B', b'C', b'D'],
      vec![b'B', b'B', b'C', b'C'],
      vec![b'E', b'E', b'E', b'C'],
    ];
    let clusters = get_clusters(&map);
    assert_eq!(clusters.len(), 5);
  }

  #[test]
  fn test_run_data() {
    let map: Vec<Vec<u8>> = vec![
      vec![b'A', b'A', b'A', b'A'],
      vec![b'B', b'B', b'C', b'D'],
      vec![b'B', b'B', b'C', b'C'],
      vec![b'E', b'E', b'E', b'C'],
    ];
    assert_eq!(run_data(&map), (140, 0));
  }

  #[test]
  fn test_run_data_larger() {
    let map: Vec<Vec<u8>> = vec![
      vec![b'O', b'O', b'O', b'O', b'O'],
      vec![b'O', b'X', b'O', b'X', b'O'],
      vec![b'O', b'O', b'O', b'O', b'O'],
      vec![b'O', b'X', b'O', b'X', b'O'],
      vec![b'O', b'O', b'O', b'O', b'O'],
    ];
    assert_eq!(run_data(&map), (772, 0));
  }
}

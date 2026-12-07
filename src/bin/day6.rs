use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read};

use aoc2026::Day;
use multilateration::{Measurement, Point, multilaterate};

type LightId = i32;

fn to_grid(graph: &HashMap<LightId, HashSet<LightId>>) -> Vec<Vec<LightId>> {
    // Find a corner
    let (corner_id, corner_connections) = graph.iter().find(|(_, list)| list.len() == 2).unwrap();

    let lines = corner_connections
        .iter()
        .map(|adjacent_id| {
            let mut next_id = *adjacent_id;
            let mut line = vec![*adjacent_id];
            while graph[&next_id].len() == 3 {
                next_id = *graph[&next_id]
                    .iter()
                    .find(|connection_id| {
                        **connection_id != *corner_id
                            && !line.contains(connection_id)
                            && graph[connection_id].len() != 4
                    })
                    .unwrap();
                line.push(next_id);
            }
            line
        })
        .collect::<Vec<Vec<LightId>>>();
    let top_row = lines[0].as_slice();
    let left_column = lines[1].as_slice();

    let width = top_row.len() + 1;
    let height = left_column.len() + 1;

    let mut grid = Vec::new();
    grid.push({
        let mut row = Vec::new();
        row.push(*corner_id);
        row.extend_from_slice(top_row);
        row
    });

    let mut grid = vec![0; width * height];
    grid[0] = *corner_id;
    grid[1..=top_row.len()].copy_from_slice(top_row);
    for (idx, id) in left_column.iter().enumerate() {
        grid[(idx + 1) * width] = *id;
    }

    for row_idx in 1..height {
        for col_idx in 1..width {
            let i = row_idx * width + col_idx;
            let north_west_id = grid[i - width - 1];
            let north_id = grid[i - width];
            let west_id = grid[i - 1];
            grid[i] = *graph[&north_id]
                .intersection(&graph[&west_id])
                .find(|id| **id != north_west_id)
                .unwrap();
        }
    }

    grid.chunks(width).map(|row| row.to_vec()).collect()
}

fn find_coord(grid: &[Vec<LightId>], id: LightId) -> (usize, usize) {
    let row_idx = grid.iter().position(|row| row.contains(&id)).unwrap();
    let col_idx = grid[row_idx].iter().position(|value| *value == id).unwrap();
    (col_idx, row_idx)
}

fn dist((x1, y1): (usize, usize), (x2, y2): (usize, usize)) -> f64 {
    let square_diff = x2.abs_diff(x1).pow(2) + y2.abs_diff(y1).pow(2);
    (square_diff as f64).sqrt()
}

struct Day6;
impl Day for Day6 {
    type Input = HashMap<LightId, HashSet<LightId>>;
    type Part1Result = LightId;
    type Part2Result = Point;

    fn day_number() -> &'static str {
        "6"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        let mut grid = Self::Input::new();
        for line in BufReader::new(file).lines() {
            let line = line.unwrap();
            let (lhs, list) = line.split_once('-').unwrap();
            let lhs: LightId = lhs.parse().unwrap();
            for rhs in list.split(',') {
                let rhs: LightId = rhs.parse().unwrap();
                grid.entry(lhs).or_default().insert(rhs);
                grid.entry(rhs).or_default().insert(lhs);
            }
        }
        grid
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        let grid = to_grid(input);
        let row = &grid[grid.len() / 2];
        row[row.len() / 2]
    }

    fn part2(input: &Self::Input) -> Self::Part2Result {
        let grid = to_grid(input);
        let target = find_coord(&grid, 2026);
        // TODO: Look into understanding math for trilateration instead of using library
        multilaterate(vec![
            Measurement::new(Point(vec![47.0, 30.0]), dist(target, find_coord(&grid, 1))),
            Measurement::new(Point(vec![29.0, 59.0]), dist(target, find_coord(&grid, 2))),
            Measurement::new(Point(vec![56.0, 35.0]), dist(target, find_coord(&grid, 3))),
        ])
        .unwrap()
    }
}

fn main() {
    Day6::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read() {
        let input = ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"].join("\n");
        assert_eq!(
            Day6::read(input.as_bytes()),
            HashMap::from([
                (1, HashSet::from([3, 4, 6])),
                (2, HashSet::from([5, 9])),
                (3, HashSet::from([1, 8])),
                (4, HashSet::from([1, 9])),
                (5, HashSet::from([2, 6, 7])),
                (6, HashSet::from([1, 5, 8, 9])),
                (7, HashSet::from([5, 8])),
                (8, HashSet::from([3, 6, 7])),
                (9, HashSet::from([2, 4, 6])),
            ])
        );
    }

    #[test]
    fn get_center() {
        let input = ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"].join("\n");
        let input = Day6::read(input.as_bytes());
        assert_eq!(Day6::part1(&input), 6);
    }

    #[test]
    fn check_answers() {
        let (p1, p2) = Day6::answers();
        assert_eq!(p1, 246);
        assert_eq!(p2.0, vec![46.0, 38.0])
    }
}

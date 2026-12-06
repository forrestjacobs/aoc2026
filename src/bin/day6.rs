use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read};

use aoc2026::Day;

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

struct Day6;
impl Day for Day6 {
    type Input = HashMap<LightId, HashSet<LightId>>;
    type Part1Result = LightId;
    type Part2Result = LightId;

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

    fn part2(_input: &Self::Input) -> Self::Part2Result {
        0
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
        let (p1, _p2) = Day6::answers();
        assert_eq!(p1, 246);
        // assert_eq!(p2, _)
    }
}

use std::io::{BufRead, BufReader, Read};

use aoc2026::Day;

struct Day3;

impl Day3 {
    fn map_count<F>(map: &[Vec<bool>], f: F) -> usize
    where
        F: Fn(usize, usize) -> usize,
    {
        let num_rows = map.len();
        let num_cols = map[0].len();
        (0..num_rows)
            .map(|row_idx| -> usize {
                (0..num_cols)
                    .filter(|col_idx| map[row_idx][*col_idx])
                    .map(|col_idx| f(row_idx, col_idx))
                    .sum()
            })
            .sum()
    }
}

impl Day for Day3 {
    type Input = Vec<Vec<bool>>;
    type Part1Result = usize;
    type Part2Result = usize;

    fn day_number() -> &'static str {
        "3"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        BufReader::new(file)
            .lines()
            .map(|line| line.unwrap().chars().map(|c| c == '#').collect())
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        let num_rows = input.len();
        let num_cols = input[0].len();
        Self::map_count(input, |row_idx, col_idx| {
            (1..(num_rows - row_idx).min(num_cols - col_idx))
                .filter(|delta| {
                    input[row_idx][col_idx + delta]
                        && input[row_idx + delta][col_idx]
                        && input[row_idx + delta][col_idx + delta]
                })
                .count()
        })
    }

    fn part2(map: &Self::Input) -> Self::Part2Result {
        let num_rows = map.len();
        let num_cols = map[0].len();
        Self::map_count(map, |row_idx, col_idx| {
            (0..=(num_rows - row_idx - 1).min(col_idx))
                .map(|row_delta| {
                    (1..(num_cols - col_idx).min(num_rows - (row_idx + row_delta)))
                        .filter(|col_delta| {
                            map[row_idx + row_delta][col_idx + col_delta]
                                && map[row_idx + row_delta + col_delta]
                                    [col_idx + col_delta - row_delta]
                                && map[row_idx + col_delta][col_idx - row_delta]
                        })
                        .count()
                })
                .sum()
        })
    }
}

fn main() {
    Day3::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_answers() {
        let (p1, p2) = Day3::answers();
        assert_eq!(p1, 377);
        assert_eq!(p2, 1773);
    }
}

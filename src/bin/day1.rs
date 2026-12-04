use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};

use aoc2026::Day;

struct Day1;

impl Day for Day1 {
    type Input = Vec<(i32, i32)>;
    type Part1Result = i32;
    type Part2Result = i32;

    fn day_number() -> &'static str {
        "1"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        let mut id_counts = HashMap::new();
        for line in BufReader::new(file).lines() {
            let id: i32 = line.unwrap().parse().unwrap();
            *id_counts.entry(id).or_insert(0) += 1;
        }

        let mut counted_ids: Vec<(i32, i32)> = id_counts.into_iter().collect();
        counted_ids.sort_by_key(|(_, count)| *count);
        counted_ids
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        let start = input.len() - 3;
        input[start..].iter().map(|(id, _)| id).product()
    }

    fn part2(input: &Self::Input) -> Self::Part2Result {
        input[..3].iter().map(|(id, _)| id).product()
    }
}

fn main() {
    Day1::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_answers() {
        let (p1, p2) = Day1::answers();
        assert_eq!(p1, 11_420_235);
        assert_eq!(p2, 54_025_476);
    }
}

use std::io::{BufRead, BufReader, Read};

use aoc2026::Day;

const PATH: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

struct Day2;

impl Day2 {
    fn calc_distance(instructions: &[char]) -> usize {
        let (_, distance) =
            instructions
                .iter()
                .fold((0, 0), |(last_position, distance), next_char| {
                    let next_position = PATH.iter().position(|c| c == next_char).unwrap();
                    let mut distance = distance + next_position - last_position;
                    if next_position <= last_position {
                        distance += PATH.len()
                    }
                    (next_position, distance)
                });
        distance
    }

    fn lengthen_instructions(instructions: &[char]) -> Vec<char> {
        let mut order = PATH[1..].to_vec();
        order.reverse();
        order.insert(0, PATH[0]);

        let mut ordered_instructions = instructions.to_vec();
        ordered_instructions.sort_by_key(|v| order.iter().position(|c| c == v));
        ordered_instructions
    }
}

impl Day for Day2 {
    type Input = Vec<char>;
    type Part1Result = usize;
    type Part2Result = usize;

    fn day_number() -> &'static str {
        "2"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        let mut line = String::new();
        BufReader::new(file).read_line(&mut line).unwrap();
        line.trim().chars().collect()
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        Self::calc_distance(input)
    }

    fn part2(input: &Self::Input) -> Self::Part1Result {
        let long_instructions = Self::lengthen_instructions(input);
        Self::calc_distance(&long_instructions)
    }
}

fn main() {
    Day2::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_answers() {
        let (p1, p2) = Day2::answers();
        assert_eq!(p1, 3_969);
        assert_eq!(p2, 6_463);
    }
}

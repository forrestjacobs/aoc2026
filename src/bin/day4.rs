use std::io::{BufRead, BufReader, Read};

use aoc2026::Day;

fn get_shortest_instruction(code: &str) -> String {
    (1..code.len())
        .map(|size| -> Option<String> {
            (0..size)
                .map(|offset| {
                    code.chars()
                        .skip(offset)
                        .step_by(size)
                        .try_fold('?', |base, c| match (base, c) {
                            (c, '?') | ('?', c) => Some(c),
                            (a, c) if a == c => Some(c),
                            _ => None,
                        })
                })
                .collect()
        })
        .find(|instruction| instruction.is_some())
        .flatten()
        .unwrap_or_else(|| code.to_string())
}

struct Day4;
impl Day for Day4 {
    type Input = Vec<String>;
    type Part1Result = usize;
    type Part2Result = usize;

    fn day_number() -> &'static str {
        "4"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        BufReader::new(file)
            .lines()
            .map(|line| line.unwrap())
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        input
            .iter()
            .map(|barcode| get_shortest_instruction(barcode).len())
            .sum()
    }

    fn part2(input: &Self::Input) -> Self::Part2Result {
        let barcode = input.join("");
        get_shortest_instruction(&barcode).len()
    }
}

fn main() {
    Day4::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_shortest_instruction() {
        assert_eq!(get_shortest_instruction("rgbrgbrgbr"), "rgb");
        assert_eq!(get_shortest_instruction("o??v???y"), "o?yv?");
    }

    #[test]
    fn check_answers() {
        let (p1, p2) = Day4::answers();
        assert_eq!(p1, 8_124);
        assert_eq!(p2, 1_574);
    }
}

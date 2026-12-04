use std::io::{BufRead, BufReader, Read};

use aoc2026::Day;

fn get_least_instructions(barcode: &[char]) -> usize {
    (1..barcode.len())
        .find(|num_instructions| {
            barcode
                .chunks(*num_instructions)
                .try_fold(vec!['?'; *num_instructions], |pattern, chunk| {
                    pattern
                        .into_iter()
                        .zip(chunk)
                        .map(|(l, r)| match (l, *r) {
                            (c, '?') => Some(c),
                            ('?', c) => Some(c),
                            (l, r) if l == r => Some(l),
                            _ => None,
                        })
                        .collect::<Option<Vec<char>>>()
                })
                .is_some()
        })
        .unwrap_or(barcode.len())
}

struct Day4;
impl Day for Day4 {
    type Input = Vec<Vec<char>>;
    type Part1Result = usize;
    type Part2Result = usize;

    fn day_number() -> &'static str {
        "4"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        BufReader::new(file)
            .lines()
            .map(|line| line.unwrap().chars().collect())
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        input
            .iter()
            .map(|barcode| get_least_instructions(barcode))
            .sum()
    }

    fn part2(input: &Self::Input) -> Self::Part2Result {
        let barcode: Vec<char> = input.iter().flatten().copied().collect();
        get_least_instructions(&barcode)
    }
}

fn main() {
    Day4::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_answers() {
        let (p1, p2) = Day4::answers();
        assert_eq!(p1, 8_124);
        assert_eq!(p2, 1_574);
    }
}

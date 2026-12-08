use std::collections::HashMap;
use std::io::Read;
use std::str::FromStr;

use anyhow::Context;
use aoc2026::Day;

fn triangular_num(idx: usize) -> usize {
    idx * (idx + 1) / 2
}

fn triangular_idx(value: usize) -> usize {
    ((8 * value + 1).isqrt() - 1) / 2
}

fn wrapping_idx(len: usize, idx: usize) -> usize {
    if idx < len {
        idx
    } else {
        let idx = idx - len;
        let tri_idx = triangular_idx(idx);
        wrapping_idx(len, tri_idx + triangular_num(tri_idx + 1) - idx - 1)
    }
}

#[derive(Clone)]
struct PwInput {
    seed: String,
    start: usize,
    len: usize,
}

impl PwInput {
    fn calc(&self) -> String {
        let chars: Vec<char> = self.seed.chars().collect();
        let start = self.start - 1;
        (start..(start + self.len))
            .map(|idx| chars[wrapping_idx(chars.len(), idx)])
            .collect()
    }
}

impl FromStr for PwInput {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let map = s
            .lines()
            .map(|line| line.split_once(": ").context("Expected colon"))
            .collect::<anyhow::Result<HashMap<&str, &str>>>()?;
        Ok(PwInput {
            seed: map["Seed"].to_string(),
            start: map["Password start"].parse()?,
            len: map["Password length"].parse()?,
        })
    }
}

struct Day8;
impl Day for Day8 {
    type Input = PwInput;
    type Part1Result = String;
    type Part2Result = String;

    fn day_number() -> &'static str {
        "8"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        let mut file = file;
        let mut buffer = String::new();
        file.read_to_string(&mut buffer).unwrap();
        PwInput::from_str(&buffer).unwrap()
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        input.calc()
    }

    fn part2(input: &Self::Input) -> Self::Part2Result {
        let mut input = input.clone();
        input.start += 100000000000000;
        input.calc()
    }
}

fn main() {
    Day8::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_answers() {
        let (p1, p2) = Day8::answers();
        assert_eq!(p1, "sjgdckfjgdpsdcsj");
        assert_eq!(p2, "psgcdpskfjjscdps");
    }
}

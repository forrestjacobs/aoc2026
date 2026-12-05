use std::collections::{HashSet, VecDeque};
use std::io::{BufRead, BufReader, Read};
use std::str::FromStr;

use anyhow::bail;
use aoc2026::Day;

type ButtonNum = u32;

enum Button {
    Append(ButtonNum),
    Multiply(ButtonNum),
    Divide(ButtonNum),
    Replace(ButtonNum, ButtonNum),
    Octalize,
    Delete,
}

impl Button {
    fn run(&self, input: ButtonNum) -> ButtonNum {
        let result = match *self {
            Self::Append(value) => input * 10 + value,
            Self::Multiply(value) => input * value,
            Self::Divide(value) => input / value,
            Self::Replace(find, replace) => input
                .to_string()
                .replace(find.to_string().as_str(), &replace.to_string())
                .parse()
                .unwrap(),
            Self::Octalize => format!("{input:o}").parse().unwrap(),
            Self::Delete => input / 10,
        };
        // if a button would cause the value displayed by the screen to exceed four digits, that button instead does nothing
        if result > 9999 { input } else { result }
    }
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_start_matches('[').trim_end_matches(']');
        Ok(match s.chars().next().unwrap_or_default() {
            '0'..='9' => {
                if let Some((find, replace)) = s.split_once("->") {
                    Self::Replace(find.parse()?, replace.parse()?)
                } else {
                    Self::Append(s.parse()?)
                }
            }
            '*' => Self::Multiply(s.trim_start_matches('*').parse()?),
            '/' => Self::Divide(s.trim_start_matches('/').parse()?),
            'o' => Self::Octalize,
            'b' => Self::Delete,
            _ => bail!("Unable to parse"),
        })
    }
}

struct Day5;
impl Day for Day5 {
    type Input = Vec<Button>;
    type Part1Result = ButtonNum;
    type Part2Result = ButtonNum;

    fn day_number() -> &'static str {
        "5"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        let mut line = String::new();
        BufReader::new(file).read_line(&mut line).unwrap();
        line.trim()
            .split(' ')
            .map(|s| Button::from_str(s).unwrap())
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        let mut possibilities = HashSet::new();
        let value = 0;
        possibilities.insert(value);
        for button in input {
            let value = button.run(value);
            possibilities.insert(value);
            for button in input {
                let value = button.run(value);
                possibilities.insert(value);
                for button in input {
                    let value = button.run(value);
                    possibilities.insert(value);
                }
            }
        }
        possibilities.iter().sum()
    }

    fn part2(input: &Self::Input) -> Self::Part2Result {
        let mut possibilities = HashSet::new();
        possibilities.insert(0);

        let mut unvisited = VecDeque::new();
        unvisited.push_back(0);

        while let Some(value) = unvisited.pop_front() {
            for button in input {
                let value = button.run(value);
                if possibilities.insert(value) {
                    unvisited.push_back(value);
                }
            }
        }
        possibilities.iter().sum()
    }
}

fn main() {
    Day5::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_answers() {
        let (p1, p2) = Day5::answers();
        assert_eq!(p1, 20_946);
        assert_eq!(p2, 38_466_243)
    }
}

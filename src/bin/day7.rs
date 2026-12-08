use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read};
use std::str::FromStr;

use anyhow::bail;
use aoc2026::Day;

type CoordNum = i32;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct Coord {
    x: CoordNum,
    y: CoordNum,
}

impl Coord {
    fn add(&self, other: &Self) -> Self {
        Coord {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn between(&self, other: &Self) -> Self {
        Coord {
            x: (self.x + other.x) / 2,
            y: (self.y + other.y) / 2,
        }
    }
}

impl FromStr for Coord {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some((x, y)) = s.split_once(",") else {
            bail!("Expected comma");
        };
        Ok(Self {
            x: x.parse()?,
            y: y.parse()?,
        })
    }
}

type Graph = HashMap<String, HashSet<Instruction>>;

#[derive(Hash, PartialEq, Eq)]
enum Instruction {
    At(Coord),
    Offset(String, Coord),
    Between(String, String),
}

fn evaluate(label: &str, nodes: &Graph) -> Coord {
    let instructions = &nodes[label];
    if let Some(coord) = instructions
        .iter()
        .find_map(|instruction| match instruction {
            Instruction::At(coord) => Some(coord),
            _ => None,
        })
    {
        return coord.to_owned();
    }
    match instructions.iter().next() {
        Some(Instruction::Offset(other, offset)) => evaluate(other, nodes).add(offset),
        Some(Instruction::Between(a, b)) => evaluate(a, nodes).between(&evaluate(b, nodes)),
        _ => panic!("Could not evaluate {label}"),
    }
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.split_whitespace().collect();
        Ok(match parts.as_slice() {
            ["at", coord] => Self::At(Coord::from_str(coord)?),
            ["between", a, "and", b] => Self::Between(a.to_string(), b.to_string()),
            [offset, "from", other] => Self::Offset(other.to_string(), Coord::from_str(offset)?),
            _ => bail!("Could not parse '{s}'"),
        })
    }
}

struct Day7;
impl Day for Day7 {
    type Input = Graph;
    type Part1Result = Coord;
    type Part2Result = Coord;

    fn day_number() -> &'static str {
        "7"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        let mut graph = Self::Input::new();
        for line in BufReader::new(file).lines() {
            let line = line.unwrap();
            let (key, instruction) = line.split_once(" is ").unwrap();
            graph
                .entry(key.to_string())
                .or_default()
                .insert(Instruction::from_str(instruction).unwrap());
        }
        graph
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        evaluate("SHOVEL", input)
    }

    fn part2(_input: &Self::Input) -> Self::Part2Result {
        // TODO: evaluate("X", input)
        Coord { x: 0, y: 0 }
    }
}

fn main() {
    Day7::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_answers() {
        let (p1, _) = Day7::answers();
        assert_eq!(p1, Coord { x: 15684, y: 14878 });
        // assert_eq!(p2, 38_466_243)
    }
}

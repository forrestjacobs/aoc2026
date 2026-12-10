use std::{
    fmt,
    io::{BufRead, BufReader, Read},
    str::FromStr,
};

use anyhow::bail;
use aoc2026::Day;

use crate::Tile::{DamagedTrace, Obstruction, Trace};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Direction {
    N,
    E,
    S,
    W,
}

impl Direction {
    const VALUES: [Self; 4] = [Self::N, Self::E, Self::S, Self::W];

    fn row_d(&self) -> isize {
        match *self {
            Self::N => -1,
            Self::S => 1,
            _ => 0,
        }
    }

    fn col_d(&self) -> isize {
        match *self {
            Self::W => -1,
            Self::E => 1,
            _ => 0,
        }
    }

    fn opposite(&self) -> Direction {
        match *self {
            Self::N => Self::S,
            Self::E => Self::W,
            Self::S => Self::N,
            Self::W => Self::E,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
enum Tile {
    Obstruction,
    DamagedTrace,
    Trace([Direction; 2]),
}

impl Tile {
    fn connected(&self, direction: Direction, connect_damaged: bool) -> bool {
        match *self {
            Obstruction => false,
            DamagedTrace => connect_damaged,
            Trace(ref directions) => directions.contains(&direction),
        }
    }

    fn time(&self) -> u64 {
        match *self {
            Self::Trace([Direction::N, Direction::S]) => 2,
            Self::Trace([Direction::E, Direction::W]) => 3,
            Self::Trace([Direction::E, Direction::S]) => 5,
            Self::Trace([Direction::S, Direction::W]) => 7,
            Self::Trace([Direction::N, Direction::E]) => 11,
            Self::Trace([Direction::N, Direction::W]) => 13,
            _ => 0,
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Obstruction => write!(f, "#"),
            DamagedTrace => write!(f, "."),
            Self::Trace([Direction::N, Direction::S]) => write!(f, "|"),
            Self::Trace([Direction::E, Direction::W]) => write!(f, "-"),
            Self::Trace([Direction::E, Direction::S]) => write!(f, "F"),
            Self::Trace([Direction::S, Direction::W]) => write!(f, "7"),
            Self::Trace([Direction::N, Direction::E]) => write!(f, "L"),
            Self::Trace([Direction::N, Direction::W]) => write!(f, "J"),
            _ => write!(f, "!"),
        }
    }
}

impl FromStr for Tile {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "#" => Self::Obstruction,
            "." => Self::DamagedTrace,
            "|" => Self::Trace([Direction::N, Direction::S]),
            "-" => Self::Trace([Direction::E, Direction::W]),
            "F" => Self::Trace([Direction::E, Direction::S]),
            "7" => Self::Trace([Direction::S, Direction::W]),
            "L" => Self::Trace([Direction::N, Direction::E]),
            "J" => Self::Trace([Direction::N, Direction::W]),
            _ => bail!("Could not parse {s}"),
        })
    }
}

#[derive(Clone)]
struct Board {
    grid: Vec<Vec<Tile>>,
}

impl Board {
    fn width(&self) -> isize {
        self.grid[0].len() as isize
    }

    fn height(&self) -> isize {
        self.grid.len() as isize
    }

    fn get_tile(&self, row: isize, col: isize) -> Option<&Tile> {
        if row < 0 || col < 0 {
            return None;
        }
        self.grid
            .get(row as usize)
            .and_then(|row| row.get(col as usize))
    }

    fn get_adjacent_tile(&self, row: isize, col: isize, direction: &Direction) -> Option<&Tile> {
        self.get_tile(row + direction.row_d(), col + direction.col_d())
    }

    fn connected_directions(
        &self,
        row: isize,
        col: isize,
        connect_damaged: bool,
    ) -> Vec<Direction> {
        Direction::VALUES
            .iter()
            .filter(|direction| {
                self.get_adjacent_tile(row, col, direction)
                    .map(|tile| tile.connected(direction.opposite(), connect_damaged))
                    .unwrap_or(false)
            })
            .cloned()
            .collect()
    }

    fn time(&self, row: isize, col: isize) -> u64 {
        self.get_tile(row, col).unwrap().time() * (1 + row as u64 + 1000 * (col as u64))
    }

    fn set_tile(&mut self, row: isize, col: isize, tile: Tile) {
        self.grid[row as usize][col as usize] = tile;
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.grid {
            let str: String = row.iter().map(|tile| tile.to_string()).collect();
            writeln!(f, "{str}")?;
        }
        Ok(())
    }
}

struct Day9;
impl Day for Day9 {
    type Input = Board;
    type Part1Result = u64;
    type Part2Result = u64;

    fn day_number() -> &'static str {
        "9"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        Board {
            grid: BufReader::new(file)
                .lines()
                .map(|line| {
                    line.unwrap()
                        .chars()
                        .map(|c| Tile::from_str(&c.to_string()).unwrap())
                        .collect()
                })
                .collect(),
        }
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        let mut board = input.clone();
        let width = board.width();
        let height = board.height();
        let mut changes = true;
        while changes {
            changes = false;
            for connect_damaged in [true, false] {
                for row in 0..height {
                    for col in 0..width {
                        if board.get_tile(row, col) == Some(&Tile::DamagedTrace) {
                            let directions = board.connected_directions(row, col, connect_damaged);
                            if directions.len() == 2 {
                                changes = true;
                                board.set_tile(
                                    row,
                                    col,
                                    Tile::Trace(directions.try_into().unwrap()),
                                )
                            }
                        }
                    }
                }
            }
        }
        (0..height)
            .map(|row| -> u64 { (0..width).map(|col| board.time(row, col)).sum() })
            .sum()
    }

    fn part2(_input: &Self::Input) -> Self::Part2Result {
        0
    }
}

fn main() {
    Day9::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_example() {
        let board = Day9::read("...#..\n......\nF...F.\nL..7..\n......\n...#..\n".as_bytes());
        assert_eq!(Day9::part1(&board), 290521);
    }

    #[test]
    fn check_answers() {
        let (p1, _p2) = Day9::answers();
        assert_eq!(p1, 7_987_168_531);
    }
}

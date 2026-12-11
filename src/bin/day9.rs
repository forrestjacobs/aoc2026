use std::{
    fmt,
    io::{BufRead, BufReader, Read},
    str::FromStr,
};

use crate::Direction::{E, N, S, W};
use anyhow::bail;
use aoc2026::Day;

#[derive(PartialEq, Eq)]
struct Coord {
    row: isize,
    col: isize,
}

impl Coord {
    fn add(&self, other: &Coord) -> Coord {
        Coord {
            row: self.row + other.row,
            col: self.col + other.col,
        }
    }

    fn update(&mut self, other: &Coord) {
        self.row += other.row;
        self.col += other.col;
    }
}

struct CoordIterator {
    width: isize,
    len: isize,
    next_val: isize,
}

impl CoordIterator {
    fn new(width: isize, height: isize) -> Self {
        CoordIterator {
            width,
            len: width * height,
            next_val: 0,
        }
    }
}

impl Iterator for CoordIterator {
    type Item = Coord;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next_val == self.len {
            return None;
        }
        let result = Coord {
            row: self.next_val / self.width,
            col: self.next_val % self.width,
        };
        self.next_val += 1;
        Some(result)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Direction {
    N,
    E,
    S,
    W,
}

impl Direction {
    const VALUES: [Self; 4] = [N, E, S, W];

    fn coord(&self) -> Coord {
        match *self {
            N => Coord { row: -1, col: 0 },
            E => Coord { col: 1, row: 0 },
            S => Coord { row: 1, col: 0 },
            W => Coord { col: -1, row: 0 },
        }
    }

    fn opposite(&self) -> Direction {
        match *self {
            N => S,
            E => W,
            S => N,
            W => E,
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
    fn time(&self) -> u64 {
        match *self {
            Self::Trace([N, S]) => 2,
            Self::Trace([E, W]) => 3,
            Self::Trace([E, S]) => 5,
            Self::Trace([S, W]) => 7,
            Self::Trace([N, E]) => 11,
            Self::Trace([N, W]) => 13,
            _ => 0,
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::Obstruction => write!(f, "█"),
            Self::DamagedTrace => write!(f, "░"),
            Self::Trace([N, S]) => write!(f, "│"),
            Self::Trace([E, W]) => write!(f, "─"),
            Self::Trace([E, S]) => write!(f, "┌"),
            Self::Trace([S, W]) => write!(f, "┐"),
            Self::Trace([N, E]) => write!(f, "└"),
            Self::Trace([N, W]) => write!(f, "┘"),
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
            "|" => Self::Trace([N, S]),
            "-" => Self::Trace([E, W]),
            "F" => Self::Trace([E, S]),
            "7" => Self::Trace([S, W]),
            "L" => Self::Trace([N, E]),
            "J" => Self::Trace([N, W]),
            _ => bail!("Could not parse {s}"),
        })
    }
}

#[derive(PartialEq, Eq)]
enum Connection {
    Wire,
    Wall,
    Open,
}

enum FillTechnique {
    Corner,
    Dangling,
    Lookahead,
}

#[derive(Clone)]
struct Board {
    grid: Vec<Vec<Tile>>,
}

impl Board {
    fn coord_iter(&self) -> CoordIterator {
        CoordIterator::new(self.grid[0].len() as isize, self.grid.len() as isize)
    }

    fn get_tile(&self, coord: &Coord) -> Option<&Tile> {
        if coord.row < 0 || coord.col < 0 {
            return None;
        }
        self.grid
            .get(coord.row as usize)
            .and_then(|row| row.get(coord.col as usize))
    }

    fn get_directions(&self, coord: &Coord, kind: &[Connection]) -> Vec<Direction> {
        Direction::VALUES
            .iter()
            .filter(|direction| {
                let k = match self.get_tile(&coord.add(&direction.coord())) {
                    Some(&Tile::DamagedTrace) => Connection::Open,
                    Some(Tile::Trace(directions)) if directions.contains(&direction.opposite()) => {
                        Connection::Wire
                    }
                    _ => Connection::Wall,
                };
                kind.contains(&k)
            })
            .cloned()
            .collect()
    }

    fn time(&self) -> u64 {
        self.coord_iter()
            .map(|coord| {
                self.get_tile(&coord).unwrap().time()
                    * (1 + coord.row as u64 + 1000 * coord.col as u64)
            })
            .sum()
    }

    fn set_tile(&mut self, coord: &Coord, tile: Tile) {
        self.grid[coord.row as usize][coord.col as usize] = tile;
    }

    fn get_tile_connections(
        &mut self,
        coord: &Coord,
        technique: &FillTechnique,
    ) -> Option<[Direction; 2]> {
        if self.get_tile(coord) != Some(&Tile::DamagedTrace) {
            return None;
        }
        match *technique {
            FillTechnique::Corner => {
                let unobstructed =
                    self.get_directions(coord, &[Connection::Open, Connection::Wire]);
                if unobstructed.len() == 2 {
                    return Some(unobstructed.try_into().unwrap());
                }
            }
            FillTechnique::Dangling => {
                let wires = self.get_directions(coord, &[Connection::Wire]);
                if wires.len() == 2 {
                    return Some(wires.try_into().unwrap());
                }
            }
            FillTechnique::Lookahead => {
                let options = self.get_directions(coord, &[Connection::Open]);
                let wires = self.get_directions(coord, &[Connection::Wire]);
                if wires.len() != 1 || options.len() != 2 {
                    return None;
                }
                for option in &options {
                    let mut new_coord = coord.add(&option.coord());
                    let option_wires = self.get_directions(&new_coord, &[Connection::Wire]);
                    if option_wires.len() != 1 {
                        continue;
                    }
                    let mut direction = option_wires[0].clone();
                    new_coord.update(&direction.coord());
                    while let Some(Tile::Trace(directions)) = self.get_tile(&new_coord) {
                        direction = directions
                            .iter()
                            .find(|d| **d != direction.opposite())
                            .unwrap()
                            .clone();
                        new_coord.update(&direction.coord());
                    }
                    // If we ended up in a loop, go the other way
                    if new_coord == *coord {
                        let wire = wires[0].clone();
                        return Some(
                            Direction::VALUES
                                .iter()
                                .filter(|d| **d == wire || (options.contains(d) && *d != option))
                                .cloned()
                                .collect::<Vec<Direction>>()
                                .try_into()
                                .unwrap(),
                        );
                    }
                }
            }
        }
        None
    }

    fn populate(&mut self, techniques: &[FillTechnique]) {
        let mut changes = true;
        while changes {
            changes = false;
            for technique in techniques {
                for coord in self.coord_iter() {
                    if let Some(connections) = self.get_tile_connections(&coord, technique) {
                        self.set_tile(&coord, Tile::Trace(connections));
                        changes = true;
                    }
                }
            }
        }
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
        board.populate(&[FillTechnique::Corner, FillTechnique::Dangling]);
        println!("{board}");
        board.time()
    }

    fn part2(input: &Self::Input) -> Self::Part2Result {
        let mut board = input.clone();
        board.populate(&[
            FillTechnique::Corner,
            FillTechnique::Dangling,
            FillTechnique::Lookahead,
        ]);
        println!("{board}");
        board.time()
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
        let (p1, p2) = Day9::answers();
        assert_eq!(p1, 7_987_168_531);
        assert_eq!(p2, 8_759_582_636);
    }
}

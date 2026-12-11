use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fmt;
use std::io::{BufRead, BufReader, Read};

use aoc2026::Day;

#[derive(Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Coord {
    row: isize,
    col: isize,
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "r{} c{}", self.row, self.col)
    }
}

impl Coord {
    const DIRECTIONS: [Coord; 4] = [
        Coord { row: -1, col: 0 },
        Coord { row: 0, col: 1 },
        Coord { row: 1, col: 0 },
        Coord { row: 0, col: -1 },
    ];

    fn add(&self, other: &Coord) -> Coord {
        Coord {
            row: self.row + other.row,
            col: self.col + other.col,
        }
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

#[derive(Clone, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> std::fmt::Result {
        let char = match self {
            Self::Path => '.',
            Self::Crystal => '#',
            Self::Robot => '@',
            Self::Shelter => 'S',
        };
        write!(f, "{char}")
    }
}

impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '.' => Self::Path,
            '#' => Self::Crystal,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => unreachable!(),
        }
    }
}

#[derive(Clone)]
struct Region {
    tiles: Vec<Vec<Tile>>,
    weights: Vec<Vec<usize>>,
}

impl Region {
    fn new(tiles: Vec<Vec<Tile>>) -> Self {
        let width = tiles[0].len();
        let mut region = Region {
            weights: vec![vec![usize::MAX; width]; tiles.len()],
            tiles,
        };
        for shelter in region.coords_for(&Tile::Shelter) {
            let mut step = 0;
            let mut coords = HashSet::from([shelter]);
            while !coords.is_empty() {
                for coord in &coords {
                    region.weights[coord.row as usize][coord.col as usize] = step;
                }
                step += 1;
                let old_coords = coords.clone();
                coords = old_coords
                    .iter()
                    .flat_map(|coord| region.directions(coord))
                    .filter(|coord| region.weights[coord.row as usize][coord.col as usize] > step)
                    .collect();
            }
        }
        region
    }

    fn coord_iter(&self) -> CoordIterator {
        CoordIterator::new(self.tiles[0].len() as isize, self.tiles.len() as isize)
    }

    fn tile(&self, coord: &Coord) -> Option<&Tile> {
        if coord.row < 0 || coord.col < 0 {
            return None;
        }
        self.tiles
            .get(coord.row as usize)
            .and_then(|row| row.get(coord.col as usize))
    }

    fn moves_to_shelter(&self, coord: &Coord) -> usize {
        if coord.row < 0 || coord.col < 0 {
            return usize::MAX;
        }
        self.weights
            .get(coord.row as usize)
            .and_then(|row| row.get(coord.col as usize))
            .cloned()
            .unwrap_or(usize::MAX)
    }

    fn step(&self, start: &Coord, direction: &Coord) -> Coord {
        let end = start.add(direction);
        match self.tile(&end) {
            None | Some(Tile::Crystal) => start.clone(),
            _ => end,
        }
    }

    fn directions(&self, start: &Coord) -> HashSet<Coord> {
        Coord::DIRECTIONS
            .iter()
            .map(|direction| start.add(direction))
            .filter(|coord| {
                let tile = self.tile(coord);
                tile.is_some() && tile != Some(&Tile::Crystal)
            })
            .collect()
    }

    fn coords_for(&self, tile: &Tile) -> Vec<Coord> {
        self.coord_iter()
            .filter(|coord| self.tile(coord) == Some(tile))
            .collect()
    }

    fn min_moves_to_shelter(&self, robots: &[Coord]) -> usize {
        robots
            .iter()
            .map(|robot| self.moves_to_shelter(robot))
            .max()
            .unwrap()
    }
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.tiles {
            let line = row.iter().map(|t| t.to_string()).collect::<String>();
            writeln!(f, "{line}")?;
        }
        Ok(())
    }
}

struct Day10;
impl Day for Day10 {
    type Input = Vec<Region>;
    type Part1Result = usize;
    type Part2Result = usize;

    fn day_number() -> &'static str {
        "10"
    }

    fn read<R: Read>(file: R) -> Self::Input {
        let mut regions = Vec::new();
        let mut tiles = Vec::new();
        for line in BufReader::new(file).lines() {
            let line = line.unwrap();
            if line.is_empty() {
                regions.push(Region::new(tiles.clone()));
                tiles.clear();
            } else {
                tiles.push(line.chars().map(Tile::from).collect());
            }
        }
        regions.push(Region::new(tiles));
        regions
    }

    fn part1(input: &Self::Input) -> Self::Part1Result {
        input
            .iter()
            .map(|region| -> usize {
                region
                    .coords_for(&Tile::Robot)
                    .into_iter()
                    .map(|robot| region.moves_to_shelter(&robot))
                    .sum()
            })
            .product()
    }

    fn part2(input: &Self::Input) -> Self::Part2Result {
        input
            .iter()
            .map(|region| -> usize {
                let start = region.coords_for(&Tile::Robot);
                let goal = region.coords_for(&Tile::Shelter);

                // A* but each node is the set of robot positions
                let mut open = BinaryHeap::from([(
                    Reverse(region.min_moves_to_shelter(&start)),
                    start.clone(),
                )]);
                let mut distance = HashMap::from([(start.clone(), 0)]);

                while let Some((_, current)) = open.pop() {
                    if goal == current {
                        return distance[&current];
                    }

                    let new_dist = distance[&current] + 1;
                    for direction in Coord::DIRECTIONS {
                        let next: Vec<Coord> =
                            current.iter().map(|c| region.step(c, &direction)).collect();
                        if new_dist < distance.get(&next).cloned().unwrap_or(usize::MAX) {
                            distance.insert(next.clone(), new_dist);
                            open.push((
                                Reverse(new_dist + region.min_moves_to_shelter(&next)),
                                next,
                            ));
                        }
                    }
                }

                unreachable!()
            })
            .product()
    }
}

fn main() {
    Day10::main();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_answers() {
        let (p1, _p2) = Day10::answers();
        assert_eq!(p1, 53_973_319_680);
        //         assert_eq!(p2, 8_759_582_636);
    }
}

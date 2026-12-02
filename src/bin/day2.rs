use aoc2026::print_answers;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};

const PATH: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn get_instructions<R: Read>(file: R) -> Vec<char> {
    let mut line = String::new();
    BufReader::new(file).read_line(&mut line).unwrap();
    line.trim().chars().collect()
}

fn lengthen_instructions(instructions: &[char]) -> Vec<char> {
    let mut order = PATH[1..].to_vec();
    order.reverse();
    order.insert(0, PATH[0]);

    let mut ordered_instructions = instructions.to_vec();
    ordered_instructions.sort_by_key(|v| order.iter().position(|c| c == v));
    ordered_instructions
}

fn calc_distance(instructions: &[char]) -> usize {
    let (_, distance) = instructions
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

fn parse_and_calc() -> (usize, usize) {
    let file = File::open("input/day2.txt").unwrap();
    let instructions = get_instructions(file);
    let long_instructions = lengthen_instructions(&instructions);
    (
        calc_distance(&instructions),
        calc_distance(&long_instructions),
    )
}

fn main() {
    print_answers(parse_and_calc());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_answers() {
        let (p1, p2) = parse_and_calc();
        assert_eq!(p1, 3_969);
        assert_eq!(p2, 6_463);
    }
}

use aoc2026::print_answers;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};

fn ids_ordered_by_count<R: Read>(file: R) -> Vec<(i32, i32)> {
    let mut id_counts = HashMap::new();
    for line in BufReader::new(file).lines() {
        let id: i32 = line.unwrap().parse().unwrap();
        *id_counts.entry(id).or_insert(0) += 1;
    }

    let mut counted_ids: Vec<(i32, i32)> = id_counts.into_iter().collect();
    counted_ids.sort_by_key(|(_, count)| *count);
    counted_ids
}

fn calc_p1(ordered_ids: &[(i32, i32)]) -> i32 {
    let start = ordered_ids.len() - 3;
    ordered_ids[start..].iter().map(|(id, _)| id).product()
}

fn calc_p2(ordered_ids: &[(i32, i32)]) -> i32 {
    ordered_ids[..3].iter().map(|(id, _)| id).product()
}

fn parse_and_calc() -> (i32, i32) {
    let file = File::open("input/day1.txt").unwrap();
    let ordered_ids = ids_ordered_by_count(file);
    (calc_p1(&ordered_ids), calc_p2(&ordered_ids))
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
        assert_eq!(p1, 11_420_235);
        assert_eq!(p2, 54_025_476);
    }
}

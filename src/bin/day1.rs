use aoc2026::print_answers;
use std::fs;

fn parse(input: &str) -> Vec<i32> {
    input
        .trim()
        .split("\n")
        .map(|line| line.parse().unwrap())
        .collect::<Vec<i32>>()
}

fn ids_ordered_by_count(ids: &[i32]) -> Vec<i32> {
    let mut ordered_ids: Vec<i32> = Vec::from(ids);
    ordered_ids.sort();

    let mut counted_ids: Vec<(i32, usize)> = ordered_ids
        .chunk_by(|l, r| l == r)
        .map(|chunk| (chunk[0], chunk.len()))
        .collect();
    counted_ids.sort_by_key(|(_, count)| *count);
    counted_ids.into_iter().map(|(id, _)| id).collect()
}

fn calc_p1(ordered_ids: &[i32]) -> i32 {
    ordered_ids[ordered_ids.len() - 3..].iter().product()
}

fn calc_p2(ordered_ids: &[i32]) -> i32 {
    ordered_ids[..3].iter().product()
}

fn parse_and_calc() -> (i32, i32) {
    let input = parse(&fs::read_to_string("input/day1.txt").unwrap());
    let ordered_ids = ids_ordered_by_count(&input);
    (calc_p1(&ordered_ids), calc_p2(&ordered_ids))
}

fn main() {
    print_answers(parse_and_calc());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_p1_answers() {
        let (p1, p2) = parse_and_calc();
        assert_eq!(p1, 11420235);
        assert_eq!(p2, 54025476);
    }
}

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

fn calc_p1(ids: &[i32]) -> i32 {
    let ordered_ids = ids_ordered_by_count(ids);
    ordered_ids[ordered_ids.len() - 3..].iter().product()
}

fn calc_p2(ids: &[i32]) -> i32 {
    let ordered_ids = ids_ordered_by_count(ids);
    ordered_ids[..3].iter().product()
}

fn parse_and_calc() -> (i32, i32) {
    let input = parse(&fs::read_to_string("input/day1.txt").unwrap());
    (calc_p1(&input), calc_p2(&input))
}

fn main() {
    let result = parse_and_calc();
    println!("{result:#?}")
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

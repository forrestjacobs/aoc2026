use std::{fmt::Display, fs::File, io::Read};

pub trait Day {
    type Input;
    type Part1Result: Display;
    type Part2Result: Display;

    fn day_number() -> &'static str;
    fn read<R: Read>(file: R) -> Self::Input;
    fn part1(input: &Self::Input) -> Self::Part1Result;
    fn part2(input: &Self::Input) -> Self::Part2Result;

    fn compute<R: Read>(file: R) -> (Self::Part1Result, Self::Part2Result) {
        let input = Self::read(file);
        (Self::part1(&input), Self::part2(&input))
    }

    fn answers() -> (Self::Part1Result, Self::Part2Result) {
        let number = Self::day_number();
        let file = File::open(format!("input/day{number}.txt")).unwrap();
        Self::compute(file)
    }

    fn main() {
        let (part1_answer, part2_answer) = Self::answers();
        println!("Part 1: {part1_answer}");
        println!("Part 2: {part2_answer}");
    }
}

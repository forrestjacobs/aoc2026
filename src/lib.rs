use std::fmt::Display;

pub fn print_answer<P1: Display>(part1_answer: P1) {
    println!("Part 1: {part1_answer}");
}

pub fn print_answers<P1: Display, P2: Display>((part1_answer, part2_answer): (P1, P2)) {
    println!("Part 1: {part1_answer}");
    println!("Part 2: {part2_answer}");
}

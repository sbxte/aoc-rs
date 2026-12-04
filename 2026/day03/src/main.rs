use std::time::Instant;

use aoc2026d03l::{p1, p2};

const DAY: usize = 03;

fn main() {
    let input = include_str!("input.txt");

    let start = Instant::now();
    println!("Day {DAY} part 1: {}", p1::part1(input));
    println!("Elapsed: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Day {DAY} part 2: {}", p2::part2(input));
    println!("Elapsed: {:?}", start.elapsed());
}

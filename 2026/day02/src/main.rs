use std::time::Instant;

mod p1;
mod p2;

fn main() {
    let input = include_str!("input.txt");

    let start = Instant::now();
    println!("Day 02 part 1: {}", p1::part1(input));
    println!("Elapsed: {:?}", start.elapsed());

    let start = Instant::now();
    println!("Day 02 part 2: {}", p2::part2(input));
    println!("Elapsed: {:?}", start.elapsed());
}

use crate::*;

pub fn part2(input: &str) -> V2 {
    let map = parse(input);
    solve(map, "X")
}

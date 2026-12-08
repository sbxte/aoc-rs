use crate::*;

pub fn part2(input: &str) -> String {
    let mut r = parse(input);
    r.pw_start += 100000000000000;
    solve(r)
}

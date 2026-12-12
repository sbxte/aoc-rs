use crate::*;

pub fn part1(input: &str) -> V2 {
    let map = parse(input);
    solve(map, "SHOVEL")
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!(part1(input), V2::from((10185, 13797)));
    }
}

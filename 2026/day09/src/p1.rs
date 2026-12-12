use super::*;

pub fn part1(input: &str) -> u64 {
    sweep::solve(input).unwrap_or_else(|| solve::<false>(input))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample_tiny() {
        let input = "F-7
|#|
L-J
";
        assert_eq!(part1(input), 50104);
    }

    #[test]
    fn sample_small() {
        let input = "...#..
......
F...F.
L..7..
......
...#..
";
        assert_eq!(part1(input), 290521);
    }

    #[test]
    fn sample_large() {
        let input = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";
        assert_eq!(part1(input), 1853455);
    }
}

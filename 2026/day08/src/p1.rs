use crate::*;

pub fn part1(input: &str) -> String {
    solve(parse(input))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(part1(input), "dceacbed");
    }
}

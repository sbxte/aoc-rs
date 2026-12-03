#[inline]
fn c2p(c: u8) -> u32 {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        x => unreachable!("Invalid char code: {x}"),
    }
}

#[inline]
fn dist(p1: u32, p2: u32) -> u32 {
    if p2 == p1 {
        return 6;
    }

    // assumes can move backwards
    // let a = (p1 + 6 - p2).rem_euclid(6);
    // let b = (p2 + 6 - p1).rem_euclid(6);
    // a.min(b)

    // can only move forwards
    (p2 + 6 - p1).rem_euclid(6)
}

pub fn part1(input: &str) -> u32 {
    let mut pos = 0;
    let mut total = 0;
    for c in input.trim().as_bytes() {
        let np = c2p(*c);
        let d = dist(pos, np);
        total += d;
        pos = np;
    }
    total
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample1() {
        let input = "obbvb";
        assert_eq!(part1(input), 16);
    }
    #[test]
    fn sample2() {
        let input = "roygbv";
        assert_eq!(part1(input), 11);
    }
    #[test]
    fn sample3() {
        let input = "vbgyor";
        assert_eq!(part1(input), 30);
    }
    #[test]
    fn sample4() {
        let input = "vvvvvv";
        assert_eq!(part1(input), 35);
    }
}

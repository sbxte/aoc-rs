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

    (p2 + 6 - p1).rem_euclid(6)
}

#[inline]
fn fixed_dist(counts: [u32; 6]) -> u32 {
    counts
        .into_iter()
        .filter(|x| *x > 0)
        .fold(0, |acc, x| acc + (x - 1) * 6)
}

fn var_dist(counts: [u32; 6]) -> u32 {
    let order = [0, 5, 4, 3, 2, 1];

    let mut prev = 0;
    let mut total = 0;

    for ord in order {
        if counts[ord as usize] == 0 {
            continue;
        }
        let d = dist(prev, ord);
        prev = ord;
        total += d;
    }

    total
}

pub fn part2(input: &str) -> u32 {
    let mut counts = [0; 6];
    for c in input.trim().as_bytes() {
        let color = c2p(*c) as usize;
        counts[color] += 1;
    }

    fixed_dist(counts) + var_dist(counts)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample1() {
        let input = "rybryb";
        assert_eq!(part2(input), 32);
    }
    #[test]
    fn sample2() {
        let input = "vrvbvg";
        assert_eq!(part2(input), 33);
    }
    #[test]
    fn sample3() {
        let input = "groovyyoyo";
        assert_eq!(part2(input), 55);
    }
    #[test]
    fn sample4() {
        let input = "roygbvroygbvroygbv";
        assert_eq!(part2(input), 103);
    }
}

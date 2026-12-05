use super::*;

pub fn parse(input: &str) -> Vec<Button> {
    input
        .trim()
        .as_bytes()
        .split(|b| *b == b' ')
        .map(|b| parse_btn(b))
        .collect()
}

#[inline(always)]
fn expand<F: Fn(u32) -> u32>(
    f: F,
    fresh: &[u16],
    tmp: &mut [u16],
    numbers: &mut [bool; 10_000],
    next: &mut [u16],
    mut next_len: usize,
    sum: &mut u32,
) -> usize {
    let tmp = &mut tmp[..fresh.len()];
    for (t, &n) in tmp.iter_mut().zip(fresh) {
        *t = f(n as u32) as u16;
    }

    for &nn in tmp.iter() {
        unsafe {
            let seen = numbers.get_unchecked_mut(nn as usize);
            let is_new = !*seen;
            *seen = true;
            *next.get_unchecked_mut(next_len) = nn;
            next_len += is_new as usize;
            *sum += nn as u32 * is_new as u32;
        }
    }

    next_len
}

pub fn part2(input: &str) -> u32 {
    let buttons = parse(input);

    let mut numbers = [false; 10_000];
    let mut fresh_nums = vec![0u16; 10_001];
    let mut next_nums = vec![0u16; 10_001];
    let mut tmp = vec![0u16; 10_001];

    // fresh_nums[0] is already 0
    let mut fresh_len = 1usize;
    numbers[0] = true;

    let mut sum = 0u32;

    while fresh_len > 0 {
        let mut next_len = 0usize;
        let fresh = &fresh_nums[..fresh_len];

        for b in &buttons {
            next_len = match *b {
                Button::Apnd(x) => expand(
                    |n| {
                        let v = n * 10 + x;
                        if v > 9999 { n } else { v }
                    },
                    fresh,
                    &mut tmp,
                    &mut numbers,
                    &mut next_nums,
                    next_len,
                    &mut sum,
                ),
                Button::Mul(x) => expand(
                    |n| {
                        let v = n * x;
                        if v > 9999 { n } else { v }
                    },
                    fresh,
                    &mut tmp,
                    &mut numbers,
                    &mut next_nums,
                    next_len,
                    &mut sum,
                ),
                Button::Div(x) => expand(
                    |n| n / x,
                    fresh,
                    &mut tmp,
                    &mut numbers,
                    &mut next_nums,
                    next_len,
                    &mut sum,
                ),
                Button::Rep(x, y) => expand(
                    |n| {
                        if n < 10 {
                            if n == x { y } else { n }
                        } else {
                            unrolled_rep(n, x, y)
                        }
                    },
                    fresh,
                    &mut tmp,
                    &mut numbers,
                    &mut next_nums,
                    next_len,
                    &mut sum,
                ),
                Button::Oct => expand(
                    |n| crate::lut::OCT_LUT[n as usize] as u32,
                    fresh,
                    &mut tmp,
                    &mut numbers,
                    &mut next_nums,
                    next_len,
                    &mut sum,
                ),
                Button::Bksp => expand(
                    |n| n / 10,
                    fresh,
                    &mut tmp,
                    &mut numbers,
                    &mut next_nums,
                    next_len,
                    &mut sum,
                ),
                Button::End => next_len,
            };
        }

        core::mem::swap(&mut fresh_nums, &mut next_nums);
        fresh_len = next_len;
    }

    sum
}

#[cfg(test)]
mod test {
    use super::*;

    fn part2_ref(input: &str) -> u32 {
        let buttons = parse(input);
        let mut numbers = [false; 10_000];
        let mut fresh = vec![0u32];
        numbers[0] = true;
        let mut sum = 0u32;
        while !fresh.is_empty() {
            let mut next = vec![];
            for b in &buttons {
                for &n in &fresh {
                    let nn = apply_btn(b, n);
                    if !numbers[nn as usize] {
                        numbers[nn as usize] = true;
                        sum += nn;
                        next.push(nn);
                    }
                }
            }
            fresh = next;
        }
        sum
    }

    #[test]
    fn sample() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part2(input), 35332647);
    }

    #[test]
    fn matches_apply_btn() {
        // xorshift, fixed seed so failures reproduce
        let mut s: u64 = 0x1234_5678_9abc_def1;
        let mut rng = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        for _ in 0..2000 {
            let k = 3 + (rng() % 8) as usize;
            let mut parts = vec![];
            for _ in 0..k {
                let kind = rng() % 6;
                // digit in lo..=9
                let mut dig = |lo: u64| lo + rng() % (10 - lo);
                let p = match kind {
                    0 => format!("[{}]", dig(0)),
                    1 => format!("[*{}]", dig(0)),
                    2 => format!("[/{}]", dig(1)),
                    3 => format!("[{}->{}]", dig(0), dig(0)),
                    4 => "[oct]".to_string(),
                    _ => "[bksp]".to_string(),
                };
                parts.push(p);
            }
            let input = parts.join(" ");
            assert_eq!(part2(&input), part2_ref(&input), "input: {input}");
        }
    }
}

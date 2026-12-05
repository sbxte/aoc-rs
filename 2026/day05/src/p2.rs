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
) -> usize {
    let tmp = &mut tmp[..fresh.len()];
    for (t, &n) in tmp.iter_mut().zip(fresh) {
        *t = f(n as u32) as u16;
    }

    let mut k = 0usize;
    for i in 0..tmp.len() {
        unsafe {
            let nn = *tmp.get_unchecked(i);
            *tmp.get_unchecked_mut(k) = nn;
            k += !*numbers.get_unchecked(nn as usize) as usize;
        }
    }

    for &nn in tmp[..k].iter() {
        unsafe {
            let seen = numbers.get_unchecked_mut(nn as usize);
            let is_new = !*seen;
            *seen = true;
            *next.get_unchecked_mut(next_len) = nn;
            next_len += is_new as usize;
        }
    }

    next_len
}

#[inline(always)]
fn solve(buttons: &[Button]) -> u32 {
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

        sum += fresh.iter().map(|&v| v as u32).sum::<u32>();

        for b in buttons {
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
                ),
                Button::Div(x) => {
                    if x == 0 {
                        unsafe { unreachable_unchecked() }
                    }
                    let m = (1u64 << 32) / x as u64 + 1;
                    expand(
                        move |n| ((n as u64 * m) >> 32) as u32,
                        fresh,
                        &mut tmp,
                        &mut numbers,
                        &mut next_nums,
                        next_len,
                    )
                }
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
                ),
                Button::Oct => expand(
                    |n| crate::lut::OCT_LUT[n as usize] as u32,
                    fresh,
                    &mut tmp,
                    &mut numbers,
                    &mut next_nums,
                    next_len,
                ),
                Button::Bksp => expand(
                    |n| n / 10,
                    fresh,
                    &mut tmp,
                    &mut numbers,
                    &mut next_nums,
                    next_len,
                ),
                Button::End => next_len,
            };
        }

        core::mem::swap(&mut fresh_nums, &mut next_nums);
        fresh_len = next_len;
    }

    sum
}

fn solve_generic(buttons: &[Button]) -> u32 {
    solve(buttons)
}

/// Same code as `solve_generic`, compiled with AVX2 enabled so pass 1 can use
/// 256-bit vectors. Only call after checking `is_x86_feature_detected!`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn solve_avx2(buttons: &[Button]) -> u32 {
    solve(buttons)
}

pub fn part2(input: &str) -> u32 {
    let buttons = parse(input);

    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        return unsafe { solve_avx2(&buttons) };
    }

    solve_generic(&buttons)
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
    fn reciprocal_div_is_exact() {
        for x in 1..=9u64 {
            let m = (1u64 << 32) / x + 1;
            for n in 0..=9999u64 {
                assert_eq!((n * m) >> 32, n / x, "n={n} x={x}");
            }
        }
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
            let expected = part2_ref(&input);
            let buttons = parse(&input);

            assert_eq!(part2(&input), expected, "input: {input}");

            // portable path, always testable
            assert_eq!(solve_generic(&buttons), expected, "generic, input: {input}");

            // AVX2 path, when this machine has it
            #[cfg(target_arch = "x86_64")]
            if is_x86_feature_detected!("avx2") {
                assert_eq!(
                    unsafe { solve_avx2(&buttons) },
                    expected,
                    "avx2, input: {input}"
                );
            }
        }
    }
}

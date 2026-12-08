#![allow(nonstandard_style)]

pub mod p1;
pub mod p2;

pub struct ParseResult<'s> {
    pub seed: &'s [u8],
    pub pw_start: usize,
    pub pw_len: usize,
}

fn parse<'s>(input: &'s str) -> ParseResult<'s> {
    unsafe {
        let mut iter = input.trim().as_bytes().split(|b| *b == b'\n');
        let seed = &iter.next().unwrap()[6..];
        let pw_start = str::from_utf8_unchecked(&iter.next().unwrap()[16..])
            .parse()
            .unwrap_unchecked();
        let pw_len = str::from_utf8_unchecked(&iter.next().unwrap()[17..])
            .parse()
            .unwrap_unchecked();

        ParseResult {
            seed,
            pw_start,
            pw_len,
        }
    }
}

// Finds largest m such that tn(m) <= n
#[inline]
fn tnid(n: usize) -> usize {
    let v = 1 + 8 * n;
    if v >= 1 << 52 {
        // Apparently software isqrt is faster for this
        return (v.isqrt() - 1) / 2;
    }
    ((v as f64).sqrt() as usize - 1) / 2
}

// n-th Triangular number
// 0 indexed ranging btw
#[inline]
fn tn(n: usize) -> usize {
    n * (n + 1) / 2
}

fn solve_general<'s>(input: ParseResult<'s>) -> String {
    let mut buf: Vec<_> = ((input.pw_start - 1)..(input.pw_start + input.pw_len - 1)).collect();
    let slen = input.seed.len();

    let mut continues = true;
    while continues {
        continues = false;
        for x in buf.iter_mut() {
            if *x < slen {
                continue;
            }
            continues = true;

            *x = fold(*x, slen);
        }
    }

    unsafe {
        String::from_utf8_unchecked(buf.into_iter().map(|i| input.seed[i]).collect::<Vec<_>>())
    }
}

const SLEN: usize = 8;
const TABLE_SIZE: usize = 1 << 15;

const fn build_table() -> [u8; TABLE_SIZE] {
    let mut t = [0u8; TABLE_SIZE];
    let mut x = 0;
    while x < TABLE_SIZE {
        if x < SLEN {
            t[x] = x as u8;
        } else {
            let xs = x - SLEN;
            let m = ((1 + 8 * xs).isqrt() - 1) / 2;
            let i = xs - m * (m + 1) / 2;
            t[x] = t[2 * m - i];
        }
        x += 1;
    }
    t
}

static TABLE: [u8; TABLE_SIZE] = build_table();

#[inline]
fn fold(x: usize, slen: usize) -> usize {
    let xs = x - slen;
    let m = tnid(xs);
    let i = xs - tn(m);
    m + m - i
}

fn solve_table<'s>(input: ParseResult<'s>) -> String {
    let l = input.pw_len;
    if l == 0 {
        return String::new();
    }

    let mut base = input.pw_start - 1;
    let mut up = true;
    loop {
        let lo = if up { base } else { base - (l - 1) };
        if lo < TABLE_SIZE {
            break;
        }

        let xs = base - SLEN;
        let m = tnid(xs);
        let i = xs - tn(m);
        if up {
            if i + (l - 1) > m {
                break;
            }
        } else if i < l - 1 {
            break;
        }

        base = m + m - i;
        up = !up;
    }

    let mut out = Vec::with_capacity(l);
    for j in 0..l {
        let mut x = if up { base + j } else { base - j };
        while x >= TABLE_SIZE {
            x = fold(x, SLEN);
        }
        out.push(input.seed[TABLE[x] as usize]);
    }

    unsafe { String::from_utf8_unchecked(out) }
}

fn solve<'s>(input: ParseResult<'s>) -> String {
    if input.seed.len() == SLEN {
        solve_table(input)
    } else {
        solve_general(input)
    }
}

#[cfg(test)]
mod tests {
    use criterion as _;

    use super::*;

    #[test]
    fn table_matches_general() {
        let mut s: u64 = 0x1234_5678_9abc_def1;
        let mut rng = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };

        let seed = b"smqnhbjc";
        for round in 0..200_000 {
            let pw_start = match round % 3 {
                0 => 1 + rng() % 2_000,
                1 => 1 + rng() % 2_000_000_000,
                _ => 1 + rng() % 200_000_000_000_000,
            } as usize;
            let pw_len = 1 + (rng() % 48) as usize;

            let a = solve_table(ParseResult {
                seed,
                pw_start,
                pw_len,
            });
            let b = solve_general(ParseResult {
                seed,
                pw_start,
                pw_len,
            });
            assert_eq!(a, b, "start {pw_start} len {pw_len}");
        }
    }
}

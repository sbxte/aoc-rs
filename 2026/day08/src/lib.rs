#![allow(nonstandard_style)]

pub mod p1;
pub mod p2;

pub struct ParseResult<'s> {
    pub seed: &'s [u8],
    pub pw_start: usize,
    pub pw_len: usize,
}

fn parse<'s>(input: &'s str) -> ParseResult<'s> {
    let bytes = input.as_bytes();
    let len = bytes.len();

    let mut i = "Seed: ".len();
    let seed_start = i;
    while bytes[i] != b'\n' {
        i += 1;
    }
    let seed = &bytes[seed_start..i];

    i += 1 + "Password start: ".len();
    let mut pw_start = 0;
    while i < len && bytes[i].wrapping_sub(b'0') < 10 {
        pw_start = 10 * pw_start + (bytes[i] - b'0') as usize;
        i += 1;
    }

    i += 1 + "Password length: ".len();
    let mut pw_len = 0;
    while i < len && bytes[i].wrapping_sub(b'0') < 10 {
        pw_len = 10 * pw_len + (bytes[i] - b'0') as usize;
        i += 1;
    }

    ParseResult {
        seed,
        pw_start,
        pw_len,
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

#[cfg(test)]
#[inline]
fn fold(x: usize, slen: usize) -> usize {
    let xs = x - slen;
    let m = tnid(xs);
    let i = xs - tn(m);
    m + m - i
}

#[cfg(test)]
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

fn fill_from_table<const REV: bool>(seed: &[u8], lo: usize, hi: usize, out: &mut [u8]) {
    let window = unsafe { TABLE.get_unchecked(lo..=hi) };
    if REV {
        for (o, &idx) in out.iter_mut().zip(window.iter().rev()) {
            *o = unsafe { *seed.get_unchecked(idx as usize) };
        }
    } else {
        for (o, &idx) in out.iter_mut().zip(window.iter()) {
            *o = unsafe { *seed.get_unchecked(idx as usize) };
        }
    }
}

// Fills `out` with the characters at positions lo..=hi, ascending when REV is
// false and descending when REV is true
fn fill_window<const REV: bool>(seed: &[u8], lo: usize, hi: usize, out: &mut [u8]) {
    let slen = seed.len();
    if slen == SLEN && hi < TABLE_SIZE {
        return fill_from_table::<REV>(seed, lo, hi, out);
    }

    let direct = if lo < slen {
        hi.min(slen - 1) + 1 - lo
    } else {
        0
    };
    let (mut rest, direct_out) = if REV {
        let (rest, direct_out) = out.split_at_mut(out.len() - direct);
        (rest, direct_out)
    } else {
        let (direct_out, rest) = out.split_at_mut(direct);
        (rest, direct_out)
    };

    let direct_chars = &seed[lo.min(slen)..lo.min(slen) + direct];
    if REV {
        for (o, &c) in direct_out.iter_mut().zip(direct_chars.iter().rev()) {
            *o = c;
        }
    } else {
        direct_out.copy_from_slice(direct_chars);
    }

    let (mut a, mut b) = (lo + direct, hi);
    while a <= b {
        let probe = if REV { b } else { a } - slen;
        let row = tnid(probe);
        let row_start = tn(row);
        let row_end = row_start + row;

        let seg_lo = (a - slen).max(row_start);
        let seg_hi = (b - slen).min(row_end);

        let src_lo = row + (row_end - seg_hi);
        let src_hi = row + (row_end - seg_lo);

        let seg_len = seg_hi + 1 - seg_lo;
        let (seg_out, tail) = std::mem::take(&mut rest).split_at_mut(seg_len);
        rest = tail;

        if REV {
            fill_window::<false>(seed, src_lo, src_hi, seg_out);
            b -= seg_len;
        } else {
            fill_window::<true>(seed, src_lo, src_hi, seg_out);
            a += seg_len;
        }
    }
}

fn solve<'s>(input: ParseResult<'s>) -> String {
    if input.pw_len == 0 {
        return String::new();
    }

    let mut out = vec![0u8; input.pw_len];
    let first = input.pw_start - 1;
    fill_window::<false>(input.seed, first, first + input.pw_len - 1, &mut out);
    unsafe { String::from_utf8_unchecked(out) }
}

#[cfg(test)]
mod tests {
    use criterion as _;

    use super::*;

    #[test]
    fn range_matches_general() {
        let mut s: u64 = 0x1234_5678_9abc_def1;
        let mut rng = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };

        let seeds: [&[u8]; 4] = [
            b"smqnhbjc",
            b"abcde",
            b"qwertyuiopasdfghjklzxcvbnm",
            b"xyzxyzxyzx",
        ];
        for round in 0..200_000 {
            let seed = seeds[(round % seeds.len() as u64) as usize];
            let pw_start = match (round / 4) % 3 {
                0 => 1 + rng() % 2_000,
                1 => 1 + rng() % 2_000_000_000,
                _ => 1 + rng() % 200_000_000_000_000,
            } as usize;
            let pw_len = 1 + (rng() % 48) as usize;

            let a = solve(ParseResult {
                seed,
                pw_start,
                pw_len,
            });
            let b = solve_general(ParseResult {
                seed,
                pw_start,
                pw_len,
            });
            assert_eq!(a, b, "seed {seed:?} start {pw_start} len {pw_len}");
        }
    }

    #[test]
    fn parse_without_trailing_newline() {
        let a = parse("Seed: abcde\nPassword start: 60\nPassword length: 8");
        let b = parse("Seed: abcde\nPassword start: 60\nPassword length: 8\n");
        assert_eq!((a.seed, a.pw_start, a.pw_len), (&b"abcde"[..], 60, 8));
        assert_eq!((b.seed, b.pw_start, b.pw_len), (&b"abcde"[..], 60, 8));
    }
}

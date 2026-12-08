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

fn solve<'s>(input: ParseResult<'s>) -> String {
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

            let xs = *x - slen;
            let tn_ilow = tnid(xs);

            let tn_low = tn(tn_ilow);

            let i = xs - tn_low;
            let x_inv = (tn_ilow) + (tn_ilow) - i;
            *x = x_inv;
        }
    }

    unsafe {
        String::from_utf8_unchecked(buf.into_iter().map(|i| input.seed[i]).collect::<Vec<_>>())
    }
}

#[cfg(test)]
mod tests {
    use criterion as _;
}

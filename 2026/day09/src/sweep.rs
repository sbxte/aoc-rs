//! Part 1 for 140x140 grids: deduce the hidden cells with whole-grid passes instead of a worklist.
//!
//! One byte per cell: bit 4 = known, low nibble = pipe shape (U=1 D=2 R=4 L=8).
//! Border, `#` and padding cells are known with an empty shape. Rows are padded to `WP` bytes
//! so the row loop is a whole number of vectors and autovectorizes.

const W: usize = 140;
const H: usize = 140;
const WP: usize = 160;
const S: usize = WP + 2;
const N: usize = S * (H + 2);
const KNOWN: u8 = 0x10;

#[inline(always)]
fn pop4(x: u8) -> u8 {
    (x & 1) + ((x >> 1) & 1) + ((x >> 2) & 1) + ((x >> 3) & 1)
}

#[inline(always)]
fn mask_of(b: u8) -> u8 {
    ((b == b'|') as u8) * 3
        + ((b == b'-') as u8) * 12
        + ((b == b'F') as u8) * 6
        + ((b == b'7') as u8) * 10
        + ((b == b'L') as u8) * 5
        + ((b == b'J') as u8) * 9
}

#[inline(always)]
fn row_update(up: &[u8; S], cur: &[u8; S], down: &[u8; S], out: &mut [u8; WP]) -> u8 {
    let cl = &cur[0..WP];
    let cc = &cur[1..WP + 1];
    let cr = &cur[2..WP + 2];
    let u = &up[1..WP + 1];
    let d = &down[1..WP + 1];
    let mut changed = 0u8;
    for j in 0..WP {
        let c = cc[j];
        let (uu, dd, r, l) = (u[j], d[j], cr[j], cl[j]);
        // edges that neighbors force towards us / neighbors that are known
        let f = ((uu >> 1) & 1) | ((dd & 1) << 1) | (((r >> 3) & 1) << 2) | (((l >> 2) & 1) << 3);
        let k = ((uu >> 4) & 1) | (((dd >> 4) & 1) << 1) | (((r >> 4) & 1) << 2) | (((l >> 4) & 1) << 3);
        let blocked = k & !f;
        let by_f = pop4(f) == 2;
        let by_b = pop4(blocked) == 2;
        let shape = if by_f { f } else { !blocked & 0xF };
        let resolves = ((c & KNOWN) == 0) & (by_f | by_b);
        let new = if resolves { KNOWN | shape } else { c };
        out[j] = new;
        changed |= new ^ c;
    }
    changed
}

#[inline(always)]
fn score(a: &[u8; N]) -> u64 {
    let mut ans = 0u64;
    for y in 0..H {
        let row = &a[(y + 1) * S + 1..(y + 1) * S + 1 + W];
        let mut s0 = 0u32;
        let mut s1 = 0u32;
        for x in 0..W {
            let c = row[x];
            let m = c & 0xF;
            let mt = if c & KNOWN != 0 {
                ((m == 3) as u32) * 2
                    + ((m == 12) as u32) * 3
                    + ((m == 6) as u32) * 5
                    + ((m == 10) as u32) * 7
                    + ((m == 5) as u32) * 11
                    + ((m == 9) as u32) * 13
            } else {
                0
            };
            s0 += mt;
            s1 += mt * x as u32;
        }
        ans += s0 as u64 + 1000 * s1 as u64 + (y as u64) * s0 as u64;
    }
    ans
}

#[inline(always)]
fn run(bytes: &[u8]) -> u64 {
    let mut a = [KNOWN; N];
    for y in 0..H {
        let src = &bytes[y * (W + 1)..y * (W + 1) + W];
        let dst = &mut a[(y + 1) * S + 1..(y + 1) * S + 1 + W];
        for x in 0..W {
            let c = src[x];
            let m = mask_of(c);
            dst[x] = if (m != 0) | (c == b'#') { KNOWN | m } else { 0 };
        }
    }

    // Rows are updated in place; the fixed point does not depend on the order, so alternate
    // directions and only revisit rows next to one that changed.
    let mut cur_active = [true; H + 2];
    let mut tmp = [0u8; WP];
    let mut forward = true;
    loop {
        let mut next_active = [false; H + 2];
        let mut any = false;
        for k in 0..H {
            let y = if forward { k + 1 } else { H - k };
            if !(cur_active[y - 1] | cur_active[y] | cur_active[y + 1]) {
                continue;
            }
            let (up, rest) = a.split_at_mut(y * S);
            let up: &[u8; S] = up[(y - 1) * S..].try_into().unwrap();
            let (cur, down) = rest.split_at_mut(S);
            let down: &[u8; S] = (&down[..S]).try_into().unwrap();
            let cur: &mut [u8; S] = cur.try_into().unwrap();
            if row_update(up, cur, down, &mut tmp) != 0 {
                cur[1..=WP].copy_from_slice(&tmp);
                next_active[y] = true;
                any = true;
            }
        }
        if !any {
            break;
        }
        cur_active = next_active;
        forward = !forward;
    }
    score(&a)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn run_avx2(bytes: &[u8]) -> u64 {
    run(bytes)
}

/// `None` unless the input is exactly a 140x140 grid with `\n` line endings.
pub fn solve(input: &str) -> Option<u64> {
    let bytes = input.as_bytes();
    let full = H * (W + 1);
    if !(bytes.len() == full || bytes.len() == full - 1) || bytes[W] != b'\n' {
        return None;
    }
    // A missing final newline would make the last row one byte short.
    if bytes.len() == full - 1 {
        let mut padded = [0u8; H * (W + 1)];
        padded[..full - 1].copy_from_slice(bytes);
        return Some(dispatch(&padded));
    }
    Some(dispatch(bytes))
}

fn dispatch(bytes: &[u8]) -> u64 {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        return unsafe { run_avx2(bytes) };
    }
    run(bytes)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn matches_worklist() {
        let input = include_str!("input.txt");
        assert_eq!(solve(input), Some(crate::solve::<false>(input)));

        let mut x = 12345u64;
        for k in 0..100 {
            let pct = 1 + (k % 9) as u64 * 10;
            let mut s = String::new();
            for l in input.lines() {
                for c in l.bytes() {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    s.push(if c != b'.' && c != b'#' && x % 100 < pct { '.' } else { c as char });
                }
                s.push('\n');
            }
            assert_eq!(solve(&s), Some(crate::solve::<false>(&s)));
        }
    }

    #[test]
    fn missing_trailing_newline() {
        let input = include_str!("input.txt");
        let trimmed = input.trim_end_matches('\n');
        assert_eq!(solve(trimmed), Some(crate::solve::<false>(input)));
    }

    #[test]
    fn other_sizes_fall_through() {
        assert_eq!(solve("F-7\n|#|\nL-J\n"), None);
    }
}

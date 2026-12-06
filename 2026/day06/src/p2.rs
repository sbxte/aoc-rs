use std::hint::unreachable_unchecked;

const MAX_ID: usize = 2026 + 1;
const MAX_SLEN: usize = 41;
type ID = u16;
type Map = [Light; MAX_ID];

#[derive(Debug)]
#[repr(C, align(16))]
struct Light {
    /// use 0 as sentinel value
    /// preprocessed input: 0 is never found
    neighs: [ID; 4],

    len: u8,

    affixed: bool,
}

impl Default for Light {
    fn default() -> Self {
        Self::DEFAULT
    }
}
impl Light {
    const DEFAULT: Self = Self {
        len: 0,
        neighs: [0; 4],
        affixed: false,
    };

    #[inline]
    fn add(&mut self, v: ID) {
        if self.len > 4 {
            unsafe {
                unreachable_unchecked();
            }
        }

        unsafe {
            *self.neighs.get_unchecked_mut(self.len as usize) = v;
        }
        self.len += 1;
    }

    #[inline]
    fn get_neighs(&self) -> &[ID] {
        if self.len > 4 {
            unsafe {
                unreachable_unchecked();
            }
        }

        unsafe { self.neighs.get_unchecked(..self.len as usize) }
    }

    #[inline]
    fn new_one(v: ID) -> Self {
        Self {
            len: 1,
            neighs: [v, 0, 0, 0],
            affixed: false,
        }
    }
}

#[inline(never)]
fn parse(input: &str) -> Map {
    let mut map: Map = const { [Light::DEFAULT; MAX_ID] };

    let bytes = input.trim_ascii_end().as_bytes();
    let len = bytes.len();
    let mut p = 0usize;
    let mut key: ID = 0;

    while p + 5 <= len {
        // Do not ask me to explain this

        let w = unsafe { (bytes.as_ptr().add(p) as *const u32).read_unaligned() };
        let t = w ^ 0x3030_3030;
        let non_digit = (((t & 0x7F7F_7F7F) + 0x7676_7676) | t) & 0x8080_8080;
        let l = non_digit.trailing_zeros() >> 3;
        let mut x = (t << (8 * (4 - l))) & 0x0F0F_0F0F;
        x = x.wrapping_mul(2561) >> 8;
        x = (x & 0x00FF_00FF).wrapping_mul(6553601) >> 16;
        let v = x as ID;
        let sep = unsafe { *bytes.get_unchecked(p + l as usize) };
        p += l as usize + 1;

        if sep == b'-' {
            key = v;
        } else {
            unsafe {
                map.get_unchecked_mut(key as usize).add(v);
                map.get_unchecked_mut(v as usize).add(key);
            }
        }
    }

    let mut cur: ID = 0;
    while p < len {
        let b = bytes[p];
        p += 1;
        let d = b.wrapping_sub(b'0');
        if d < 10 {
            cur = cur * 10 + d as ID;
        } else {
            if b == b'-' {
                key = cur;
            } else {
                unsafe {
                    map.get_unchecked_mut(key as usize).add(cur);
                    map.get_unchecked_mut(cur as usize).add(key);
                }
            }
            cur = 0;
        }
    }
    unsafe {
        map.get_unchecked_mut(key as usize).add(cur);
        map.get_unchecked_mut(cur as usize).add(key);
    }

    map
}

#[inline]
fn v2i(x: usize, y: usize, slen: usize) -> usize {
    y * slen + x
}

fn disp(g: &[ID], slen: usize) {
    for yi in (0..slen).rev() {
        for xi in 0..slen {
            print!("{:04} ", g[v2i(xi, yi, slen)]);
        }
        println!();
    }
}

#[inline]
fn update_targets(id: ID, pos: (usize, usize), targets: &mut [Option<(usize, usize)>; 4]) -> bool {
    match id {
        1 => targets[0] = Some(pos),
        2 => targets[1] = Some(pos),
        3 => targets[2] = Some(pos),
        2026 => targets[3] = Some(pos),
        _ => {
            return false;
        }
    }

    targets.iter().all(|t| t.is_some())
}

#[inline]
fn vsign(v: (usize, usize)) -> (isize, isize) {
    (v.0 as isize, v.1 as isize)
}

#[inline]
fn svsub(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (a.0 - b.0, a.1 - b.1)
}

#[inline]
fn svadd(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
    (a.0 + b.0, a.1 + b.1)
}

#[inline]
fn svabs(v: (isize, isize)) -> (isize, isize) {
    (v.0.abs(), v.1.abs())
}

pub fn part2(input: &str) -> (isize, isize) {
    let mut conn_map = parse(input);

    #[cfg(test)]
    let slen = 3; // the sample's grid size
    #[cfg(not(test))]
    let slen = 41;

    // Our coordinate system is
    // top left corner: (0,0)
    // top right corner: (slen - 1, 0)
    // bottom left corner: (0, slen - 1)
    // bottom right corner: (slen - 1, slen - 1)
    //
    // X+ goes right, Y+ goes down
    let mut grid: [ID; MAX_SLEN * MAX_SLEN] = [0; MAX_SLEN * MAX_SLEN];

    // Affix the first corner
    let corner_id = conn_map
        .iter()
        .enumerate()
        .find_map(|(id, ns)| if ns.len == 2 { Some(id) } else { None })
        .unwrap();
    unsafe {
        *grid.get_unchecked_mut(v2i(0, 0, slen)) = corner_id as ID;
    }

    // Affix the first 2 edges adjacent to the first corner
    unsafe {
        let corner_neighs = conn_map.get_unchecked(corner_id as usize).neighs;
        *grid.get_unchecked_mut(v2i(1, 0, slen)) = *corner_neighs.get_unchecked(0);
        *grid.get_unchecked_mut(v2i(0, 1, slen)) = *corner_neighs.get_unchecked(1);

        conn_map.get_unchecked_mut(corner_id as usize).affixed = true;
        conn_map
            .get_unchecked_mut(*corner_neighs.get_unchecked(0) as usize)
            .affixed = true;
        conn_map
            .get_unchecked_mut(*corner_neighs.get_unchecked(1) as usize)
            .affixed = true;
    }

    // Diagonal fill until 1, 2, 3, and 2026 is affixed
    let mid_diag = slen - 1;
    let mut targets = [None; 4];
    'whole_grid: for diag in 1..(2 * mid_diag) {
        let span = mid_diag - mid_diag.abs_diff(diag) + 1;

        let ba = diag.min(mid_diag);
        let bb = diag.saturating_sub(mid_diag);
        let base = (ba, bb);
        let peak = (bb, ba);

        // Affix edge cells at base and peak
        if diag < mid_diag {
            let nbase = (base.0 + 1, base.1);
            let npeak = (peak.0, peak.1 + 1);

            unsafe {
                let ibase = *grid.get_unchecked(v2i(base.0, base.1, slen));
                let ipeak = *grid.get_unchecked(v2i(peak.0, peak.1, slen));

                let inbase = *conn_map
                    .get_unchecked(ibase as usize)
                    .get_neighs()
                    .iter()
                    .find(|n| {
                        let c = conn_map.get_unchecked(**n as usize);
                        !c.affixed && c.len < 4
                    })
                    .unwrap();
                let inpeak = *conn_map
                    .get_unchecked(ipeak as usize)
                    .get_neighs()
                    .iter()
                    .find(|n| {
                        let c = conn_map.get_unchecked(**n as usize);
                        !c.affixed && c.len < 4
                    })
                    .unwrap();

                *grid.get_unchecked_mut(v2i(nbase.0, nbase.1, slen)) = inbase as ID;
                *grid.get_unchecked_mut(v2i(npeak.0, npeak.1, slen)) = inpeak as ID;

                conn_map.get_unchecked_mut(inbase as usize).affixed = true;
                conn_map.get_unchecked_mut(inpeak as usize).affixed = true;

                if update_targets(inbase, nbase, &mut targets)
                    || update_targets(inpeak, nbase, &mut targets)
                {
                    break;
                }
            }
        }

        for p in (0..span).map(|i| (base.0 - i, base.1 + i)) {
            if p.0 == 0 || p.1 == 0 {
                continue;
            }

            unsafe {
                let ipl = *grid.get_unchecked(v2i(p.0 - 1, p.1, slen));
                let ipd = *grid.get_unchecked(v2i(p.0, p.1 - 1, slen));

                let ip = *conn_map
                    .get_unchecked(ipl as usize)
                    .get_neighs()
                    .iter()
                    .find(|npl| {
                        !conn_map.get_unchecked(**npl as usize).affixed
                            && conn_map
                                .get_unchecked(ipd as usize)
                                .get_neighs()
                                .contains(&**npl)
                    })
                    .unwrap();
                *grid.get_unchecked_mut(v2i(p.0, p.1, slen)) = ip;
                conn_map.get_unchecked_mut(ip as usize).affixed = true;

                if update_targets(ip, p, &mut targets) {
                    break 'whole_grid;
                }
            }
        }
    }

    let [pos1, pos2, pos3, pos2026] = targets;
    let (pos1, pos2, pos3, pos2026) = unsafe {
        (
            vsign(pos1.unwrap_unchecked()),
            vsign(pos2.unwrap_unchecked()),
            vsign(pos3.unwrap_unchecked()),
            vsign(pos2026.unwrap_unchecked()),
        )
    };

    let x1 = svsub(pos2, pos1);
    let x2 = svsub(pos3, pos1);
    let xt = svsub(pos2026, pos1);

    let apos1 = (47, 30);
    let apos2 = (29, 59);
    let apos3 = (56, 35);

    let y1 = svsub(apos2, apos1);
    let y2 = svsub(apos3, apos1);

    let det = x1.0 * x2.1 - x2.0 * x1.1;

    let yt = (
        ((x2.1 * y1.0 - x1.1 * y2.0) * xt.0 + (-x2.0 * y1.0 + x1.0 * y2.0) * xt.1) / det,
        ((x2.1 * y1.1 - x1.1 * y2.1) * xt.0 + (-x2.0 * y1.1 + x1.0 * y2.1) * xt.1) / det,
    );

    let apost = svadd(apos1, yt);
    apost
}

#[cfg(test)]
mod test {
    use super::*;

    fn parse_line(line: &[u8]) -> ([ID; 5], u8) {
        let mut result = [0; 5];
        let mut offset = 1;

        unsafe {
            let mut ptr = line.as_ptr();
            let end = ptr.add(line.len());

            // From
            while *ptr != b'-' {
                let n = *ptr - b'0';
                *result.get_unchecked_mut(0) *= 10;
                *result.get_unchecked_mut(0) += n as ID;

                ptr = ptr.add(1);
            }
            ptr = ptr.add(1);

            while ptr < end {
                // Input is valid
                if offset > 5 {
                    unreachable_unchecked();
                }

                while ptr < end && *ptr != b',' {
                    let n = *ptr - b'0';
                    *result.get_unchecked_mut(offset) *= 10;
                    *result.get_unchecked_mut(offset) += n as ID;
                    ptr = ptr.add(1);
                }
                ptr = ptr.add(1);
                offset += 1;
            }
        }

        (result, offset as u8 - 1)
    }

    fn parse_reference(input: &str) -> Map {
        let mut map: Map = const { [Light::DEFAULT; MAX_ID] };

        for ([k, vs @ ..], count) in input
            .trim_ascii_end()
            .as_bytes()
            .split(|b| *b == b'\n')
            .map(|l| parse_line(l))
        {
            for v in &vs[..count as usize] {
                map[k as usize].add(*v);
                map[*v as usize].add(k);
            }
        }

        map
    }

    fn same_map(a: &Map, b: &Map) -> bool {
        a.iter()
            .zip(b.iter())
            .all(|(x, y)| x.len == y.len && x.neighs == y.neighs)
    }

    #[test]
    fn parse_matches_reference_on_input() {
        let input = include_str!("input.txt");
        assert!(same_map(&parse(input), &parse_reference(input)));
    }

    #[test]
    fn parse_matches_reference_on_random_inputs() {
        let mut s: u64 = 0x1234_5678_9abc_def1;
        let mut rng = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };

        for round in 0..2000 {
            let mut num = |rng: &mut dyn FnMut() -> u64| match rng() % 4 {
                0 => 1 + rng() % 9,
                1 => 10 + rng() % 90,
                2 => 100 + rng() % 900,
                _ => 1000 + rng() % 1027,
            };

            let lines = 1 + (rng() % 40) as usize;
            let mut input = String::new();
            for i in 0..lines {
                if i > 0 {
                    input.push('\n');
                }
                input.push_str(&num(&mut rng).to_string());
                input.push('-');
                let count = 1 + (rng() % 4) as usize;
                for j in 0..count {
                    if j > 0 {
                        input.push(',');
                    }
                    input.push_str(&num(&mut rng).to_string());
                }
            }
            if round % 2 == 0 {
                input.push('\n');
            }

            assert!(
                same_map(&parse(&input), &parse_reference(&input)),
                "input: {input:?}"
            );
        }
    }

    #[test]
    fn test_line_parser() {
        assert_eq!(
            parse_line("1653-1572,1598,1029".as_bytes()),
            ([1653, 1572, 1598, 1029, 0], 3)
        );
        assert_eq!(parse_line("470-1201".as_bytes()), ([470, 1201, 0, 0, 0], 1));
    }
}

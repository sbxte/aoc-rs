use std::collections::HashMap;

type ID = u32;
type Map = HashMap<ID, Neighbours>;

#[derive(Debug)]
struct Neighbours {
    len: usize,

    /// use 0 as sentinel value
    /// preprocessed input: 0 is never found
    neighs: [ID; 4],

    affixed: bool,
}

impl Default for Neighbours {
    fn default() -> Self {
        Self {
            len: 0,
            neighs: [0; 4],
            affixed: false,
        }
    }
}
impl Neighbours {
    #[inline]
    fn add(&mut self, v: ID) {
        // || self.neighs[3] == v
        // can be ommitted because uhhh we know it's impossible
        // for a cell to have more than 4 neighbours
        //
        // so on adding, it either doesn't exist in the neighbour list yet
        // or it exists already, and if it isn't the first 3 then it's the last
        if self.len == 4 || self.neighs[0] == v || self.neighs[1] == v || self.neighs[2] == v {
            return;
        }

        // TODO: use unsafe unchecked later on for optim
        self.neighs[self.len] = v;
        self.len += 1;
    }

    #[inline]
    fn get_neighs(&self) -> &[ID] {
        &self.neighs[..self.len]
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

fn parse(input: &str) -> Map {
    let mut map: Map = HashMap::new();

    for (k, vs) in input.lines().map(|l| {
        let (l, r) = l.split_once('-').unwrap();
        let l = l.parse::<ID>().unwrap();
        let r = r.split(',').map(|n| n.parse::<ID>().unwrap());
        (l, r)
    }) {
        for v in vs {
            map.entry(k)
                .and_modify(|n| n.add(v))
                .or_insert(Neighbours::new_one(v));
            map.entry(v)
                .and_modify(|n| n.add(k))
                .or_insert(Neighbours::new_one(k));
        }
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
    let mut grid: Vec<ID> = vec![0; slen * slen];

    // Affix the first corner
    let corner_id = conn_map
        .iter()
        .find_map(|(id, ns)| if ns.len == 2 { Some(*id) } else { None })
        .unwrap();
    grid[v2i(0, 0, slen)] = corner_id;

    // Affix the first 2 edges adjacent to the first corner
    let corner_neighs = conn_map[&corner_id].neighs;
    grid[v2i(1, 0, slen)] = corner_neighs[0];
    grid[v2i(0, 1, slen)] = corner_neighs[1];

    conn_map.get_mut(&corner_id).unwrap().affixed = true;
    conn_map.get_mut(&corner_neighs[0]).unwrap().affixed = true;
    conn_map.get_mut(&corner_neighs[1]).unwrap().affixed = true;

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

            let ibase = grid[v2i(base.0, base.1, slen)];
            let ipeak = grid[v2i(peak.0, peak.1, slen)];

            let inbase = *conn_map[&ibase]
                .get_neighs()
                .iter()
                .find(|n| !conn_map[n].affixed && conn_map[n].len < 4)
                .unwrap();
            let inpeak = *conn_map[&ipeak]
                .get_neighs()
                .iter()
                .find(|n| !conn_map[n].affixed && conn_map[n].len < 4)
                .unwrap();

            grid[v2i(nbase.0, nbase.1, slen)] = inbase;
            grid[v2i(npeak.0, npeak.1, slen)] = inpeak;

            conn_map.get_mut(&inbase).unwrap().affixed = true;
            conn_map.get_mut(&inpeak).unwrap().affixed = true;

            if update_targets(inbase, nbase, &mut targets)
                || update_targets(inbase, nbase, &mut targets)
            {
                break;
            }
        }

        for p in (0..span).map(|i| (base.0 - i, base.1 + i)) {
            if p.0 == 0 || p.1 == 0 {
                continue;
            }
            let ipl = grid[v2i(p.0 - 1, p.1, slen)];
            let ipd = grid[v2i(p.0, p.1 - 1, slen)];

            let ip = *conn_map[&ipl]
                .get_neighs()
                .iter()
                .filter(|npl| !conn_map[npl].affixed && conn_map[&ipd].get_neighs().contains(npl))
                .next()
                .unwrap();
            grid[v2i(p.0, p.1, slen)] = ip;
            conn_map.get_mut(&ip).unwrap().affixed = true;

            if update_targets(ip, p, &mut targets) {
                break 'whole_grid;
            }
        }
    }

    let pos1 = vsign(targets[0].unwrap());
    let pos2 = vsign(targets[1].unwrap());
    let pos3 = vsign(targets[2].unwrap());
    let pos2026 = vsign(targets[3].unwrap());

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

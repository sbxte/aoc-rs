use std::collections::{HashSet, VecDeque};
use std::hash::{BuildHasher, Hasher};

use aocutils::cartes::dim2::dir::Direction;
use aocutils::cartes::dim2::vec::Vec2;

type Pos = Vec2<isize>;
type CellId = u16;

struct Region {
    maze_count: usize,
    cell_index_bits: u32,
    start_ids: Vec<CellId>,
    dist_by_id: Vec<CellId>,
    /// Flat transition table: `next_id[id * 4 + dir as usize]`.
    next_id: Vec<CellId>,
}

// grid includes the newline bytes for speed, so no need to filter
fn parse_region(region: &str) -> Region {
    let region = region.as_bytes();
    let rows = region.iter().filter(|b| **b == b'\n').count();
    let cols = region.len() / rows;

    let maze_offset = rows - 1;
    let maze_count = (cols - 2) / maze_offset;

    // Multi-source backwards BFS from every maze's shelter 'S' to precompute exact distances & compact IDs
    let mut dists = vec![CellId::MAX; region.len()];
    let mut cell_indices = vec![CellId::MAX; region.len()];
    let mut id_to_pos = Vec::new();
    let mut dist_by_id = Vec::new();
    let mut q = VecDeque::new();

    for i in 0..maze_count as isize {
        let t = get_target_pos(i, maze_offset as isize);
        unsafe {
            *dists.get_unchecked_mut(t.to_idx(cols)) = 0;
        }
        q.push_back(t);
    }

    while let Some(p) = q.pop_front() {
        let arr_idx = p.to_idx(cols);
        let d = unsafe { *dists.get_unchecked(arr_idx) };

        let id = id_to_pos.len() as CellId;
        unsafe {
            *cell_indices.get_unchecked_mut(arr_idx) = id;
        }
        id_to_pos.push(p);
        dist_by_id.push(d);

        for dir in Direction::ALL {
            let np = p + dir.step();
            let nidx = np.to_idx(cols);
            if unsafe {
                *region.get_unchecked(nidx) != b'#' && *dists.get_unchecked(nidx) == CellId::MAX
            } {
                unsafe {
                    *dists.get_unchecked_mut(nidx) = d + 1;
                }
                q.push_back(np);
            }
        }
    }

    let num_cells = id_to_pos.len();
    let mut next_id: Vec<CellId> = vec![0; num_cells * 4];
    for (id, &p) in id_to_pos.iter().enumerate() {
        let base = id * 4;
        for dir in Direction::ALL {
            let np = p + dir.step();
            let nidx = np.to_idx(cols);
            let target_id = unsafe {
                if *region.get_unchecked(nidx) != b'#' {
                    *cell_indices.get_unchecked(nidx)
                } else {
                    id as CellId
                }
            };
            unsafe {
                *next_id.get_unchecked_mut(base + dir as usize) = target_id;
            }
        }
    }

    let start_ids = (0..maze_count as isize)
        .map(|i| {
            let pos = get_start_pos(i, maze_offset as isize);
            unsafe { *cell_indices.get_unchecked(pos.to_idx(cols)) }
        })
        .collect();

    let max_id = (num_cells.saturating_sub(1)) as u16;
    let cell_index_bits = (CellId::BITS - max_id.leading_zeros()).max(1);
    debug_assert!(cell_index_bits as usize * maze_count <= 128);

    Region {
        maze_count,
        cell_index_bits,
        start_ids,
        dist_by_id,
        next_id,
    }
}

fn parse(input: &str) -> Vec<Region> {
    let mut regions = vec![];
    let mut last_idx = 0;
    for (idx, bs) in input.as_bytes().windows(2).enumerate() {
        if !(bs[0] == b'\n' && bs[1] == b'\n') {
            continue;
        }
        regions.push(parse_region(&input[last_idx..idx + 1]));
        last_idx = idx + 2;
    }
    regions.push(parse_region(&input[last_idx..]));
    regions
}

#[inline]
fn get_target_pos(maze_idx: isize, maze_len: isize) -> Pos {
    Pos::from((maze_len * (maze_idx + 1) - 1, maze_len - 1))
}

#[inline]
fn get_start_pos(maze_idx: isize, maze_len: isize) -> Pos {
    Pos::from((1 + maze_len * maze_idx, 1))
}

#[derive(PartialEq, Eq)]
struct PathState {
    pos_hash: u128,
    f: u16,
    steps: u16,
}

struct MyHasher {
    hash: u64,
}

impl Hasher for MyHasher {
    fn finish(&self) -> u64 {
        self.hash
    }

    fn write(&mut self, _: &[u8]) {
        unreachable!("Woi you're not supposed to run this")
    }

    #[inline]
    fn write_u128(&mut self, i: u128) {
        // FxHash gave a regression from 38ms to 40ms.
        //
        // Suspected bits weren't being propagated downwards.
        // Now using SplitMix64 style
        // 38ms down to 32ms now.
        let mut h = (i as u64) ^ ((i >> 64) as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        h ^= h >> 30;
        h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h ^= h >> 27;
        self.hash = h;
    }
}

struct MyHashBuilder;

impl BuildHasher for MyHashBuilder {
    type Hasher = MyHasher;

    fn build_hasher(&self) -> Self::Hasher {
        MyHasher { hash: 0 }
    }
}

// Reference:
// - https://www.geeksforgeeks.org/dsa/dials-algorithm-optimized-dijkstra-for-small-range-weights/
// - https://en.wikipedia.org/wiki/Bucket_queue
struct DialQueue {
    // Because we're pathing through a grid,
    // F cost only changes by 0, 1, or 2 per step
    // So C=3 elements is required but we'll settle with 4
    pub buffer: [Vec<PathState>; 4],
    pub head: usize,
}

impl DialQueue {
    fn new() -> Self {
        Self {
            buffer: Default::default(),
            head: 0,
        }
    }

    #[inline]
    fn set_base(&mut self, base: usize) {
        self.head = base & (4 - 1);
    }

    #[inline]
    fn insert(&mut self, id: PathState) {
        // Mod 4 is equivalent to bit masking (4 - 1)
        unsafe {
            self.buffer
                .get_unchecked_mut(id.f as usize & (4 - 1))
                .push(id);
        }
    }

    #[inline]
    fn adv_head(&mut self) {
        self.head = (self.head + 1) & (4 - 1);
    }
}

fn solve_region(region: Region) -> usize {
    let mut open_set = DialQueue::new();
    let mut closed_set = HashSet::with_hasher(MyHashBuilder);

    let bits = region.cell_index_bits;
    let mask = (1u128 << bits) - 1;
    let n = region.maze_count;

    let mut init_hash = 0u128;
    let mut init_dist = 0u16;
    for (i, &id) in region.start_ids.iter().enumerate() {
        init_hash |= (id as u128) << (i as u32 * bits);
        init_dist = init_dist.max(unsafe { *region.dist_by_id.get_unchecked(id as usize) });
    }

    open_set.insert(PathState {
        pos_hash: init_hash,
        f: init_dist,
        steps: 0,
    });
    open_set.set_base(init_dist as usize);

    while let Some(PathState { pos_hash, f, steps }) =
        unsafe { open_set.buffer.get_unchecked_mut(open_set.head) }.pop()
    {
        if f == steps {
            return steps as usize;
        }

        'advance_pathing: {
            if !closed_set.insert(pos_hash) {
                break 'advance_pathing;
            }

            let nsteps = steps + 1;
            for dir in 0..4usize {
                let mut npos_hash = 0u128;
                let mut ndist = 0u16;
                let mut rem = pos_hash;
                let mut shift = 0u32;

                for _ in 0..n {
                    let id = (rem & mask) as usize;
                    rem >>= bits;
                    let nid = unsafe { *region.next_id.get_unchecked(id * 4 + dir) };
                    ndist = ndist.max(unsafe { *region.dist_by_id.get_unchecked(nid as usize) });
                    npos_hash |= (nid as u128) << shift;
                    shift += bits;
                }

                if npos_hash != pos_hash && !closed_set.contains(&npos_hash) {
                    open_set.insert(PathState {
                        pos_hash: npos_hash,
                        f: nsteps + ndist,
                        steps: nsteps,
                    });
                }
            }
        }

        // on unsolvable inputs, this thing spins forever
        while unsafe { open_set.buffer.get_unchecked(open_set.head) }.is_empty() {
            open_set.adv_head();
        }
    }

    unreachable!("bruh wtf no path found")
}

pub fn part2(input: &str) -> usize {
    let regions = parse(input);

    let mut total = 1;
    for reg in regions {
        total *= solve_region(reg);
    }

    total
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::*;

    #[test]
    fn sample() {
        assert_eq!(part2(SAMPLE_INPUT), 21 * 16 * 34);
    }
}

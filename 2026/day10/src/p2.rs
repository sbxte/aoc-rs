use std::collections::{BinaryHeap, HashSet, VecDeque};

use aocutils::cartes::dim2::dir::Direction;
use aocutils::cartes::dim2::vec::Vec2;

type Pos = Vec2<isize>;

#[derive(Debug)]
struct Region<'s> {
    grid: &'s [u8],
    grid_cols: usize,
    grid_rows: usize,
    maze_offset: isize,
    maze_count: isize,
    dists: Vec<u16>,
    cell_indices: Vec<u16>,
    cell_index_bits: u8,
}

// grid includes the newline bytes for speed, so no need to filter
fn parse_region<'s>(region: &'s str) -> Region<'s> {
    let region = region.as_bytes();
    let rows = region.iter().filter(|b| **b == b'\n').count();
    let cols = region.len() / rows;

    // there's a new line and an additional wall at the end
    // so subtract 2
    let maze_offset = rows - 1;
    let maze_count = (cols - 2) / maze_offset;

    // Multi-source backwards BFS from every maze's shelter 'S' to precompute exact maze distances
    let mut cell_index = 1;
    let mut dists = vec![u16::MAX; region.len()];
    let mut q = VecDeque::new();
    let mut cell_indices = vec![0; region.len()];
    for i in 0..maze_count as isize {
        let t = get_target_pos(i, maze_offset as isize);
        unsafe {
            *dists.get_unchecked_mut(t.to_idx(cols)) = 0;
        }
        q.push_back(t);
    }
    while let Some(p) = q.pop_front() {
        let arr_idx = p.1 as usize * cols + p.0 as usize;
        let d = dists[arr_idx];

        cell_indices[arr_idx] = cell_index;
        cell_index += 1;

        for dir in Direction::ALL {
            let np = p + dir.step();
            let nidx = np.to_idx(cols);
            if unsafe {
                *region.get_unchecked(nidx) != b'#' && *dists.get_unchecked(nidx) == u16::MAX
            } {
                unsafe {
                    *dists.get_unchecked_mut(nidx) = d + 1;
                }
                q.push_back(np);
            }
        }
    }

    Region {
        grid: region,
        grid_cols: cols,
        grid_rows: rows,
        maze_offset: maze_offset as isize,
        maze_count: maze_count as isize,
        dists,
        cell_indices,
        cell_index_bits: (u16::BITS - (cell_index - 1).leading_zeros()) as u8,
    }
}

fn parse<'s>(input: &'s str) -> Vec<Region<'s>> {
    let mut regions = vec![];
    let mut last_idx = 0;
    for (idx, bs) in input.as_bytes().windows(2).enumerate() {
        let b1 = bs[0];
        let b2 = bs[1];
        if !(b1 == b'\n' && b2 == b'\n') {
            continue;
        }
        let reg = parse_region(&input[last_idx..idx + 1]);
        regions.push(reg);
        last_idx = idx + 2;
    }
    let reg = parse_region(&input[last_idx..]);
    regions.push(reg);

    regions
}

#[inline]
fn cell_is_wall(region: &Region<'_>, position: Pos) -> bool {
    unsafe { *region.grid.get_unchecked(position.to_idx(region.grid_cols)) == b'#' }
}

fn move_positions(region: &Region<'_>, positions: &mut [Pos], dir: Direction, n: usize) {
    for p in &mut positions[..n] {
        let next = *p + dir.step();
        if !cell_is_wall(region, next) {
            *p = next;
        }
    }
}

#[inline]
fn get_target_pos(maze_idx: isize, maze_len: isize) -> Pos {
    Pos::from((maze_len * (maze_idx + 1) - 1, maze_len - 1))
}

#[inline]
fn get_start_pos(maze_idx: isize, maze_len: isize) -> Pos {
    Pos::from((1 + maze_len * maze_idx, 1))
}

const MAX_POSITIONS: usize = 14;

#[inline]
fn calc_dist(region: &Region<'_>, positions: &[Pos; MAX_POSITIONS]) -> usize {
    positions[..region.maze_count as usize]
        .iter()
        .fold(0, |acc, &p| {
            acc.max(unsafe { *region.dists.get_unchecked(p.to_idx(region.grid_cols)) } as usize)
        })
}

#[derive(PartialEq, Eq)]
struct PathState {
    positions: [Pos; MAX_POSITIONS],
    pos_hash: u128,
    steps: usize,
    dist: usize,
}

impl Ord for PathState {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.dist + self.steps)
            .cmp(&(other.dist + other.steps))
            .reverse()
    }
}
impl PartialOrd for PathState {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&other))
    }
}

fn solve_region(region: Region<'_>) -> usize {
    // I'm gonna kms
    assert!(region.maze_count as usize <= MAX_POSITIONS);

    let mut open_set = BinaryHeap::new();
    let mut closed_set = HashSet::new();

    let initial_positions = {
        let mut a = [Pos::zero(); MAX_POSITIONS];
        let mut pos_hash = 0;
        for i in 0..region.maze_count as usize {
            unsafe {
                let pos = get_start_pos(i as isize, region.maze_offset);
                *a.get_unchecked_mut(i) = pos;
                pos_hash = ((pos_hash as u128) << region.cell_index_bits)
                    | (*region
                        .cell_indices
                        .get_unchecked(pos.to_idx(region.grid_cols))
                        as u128);
            }
        }
        PathState {
            dist: calc_dist(&region, &a),
            positions: a,
            steps: 0,
            pos_hash,
        }
    };
    open_set.push(initial_positions);

    while let Some(PathState {
        positions: cpos,
        pos_hash,
        steps,
        dist,
    }) = open_set.pop()
    {
        if dist == 0 {
            return steps;
        }
        if !closed_set.insert(pos_hash) {
            continue;
        }

        for dir in Direction::ALL {
            let mut npos = cpos;
            move_positions(&region, &mut npos, dir, region.maze_count as usize);
            let npos_hash: u128 = (0..region.maze_count as usize).fold(0, |acc, i| unsafe {
                let id = *region
                    .cell_indices
                    .get_unchecked(npos.get_unchecked(i).to_idx(region.grid_cols));
                (acc << region.cell_index_bits) | (id as u128)
            });
            if npos != cpos && !closed_set.contains(&npos_hash) {
                open_set.push(PathState {
                    dist: calc_dist(&region, &npos),
                    positions: npos,
                    pos_hash: npos_hash,
                    steps: steps + 1,
                });
            }
        }
    }

    unreachable!("bruh wtf no path found")
}

pub fn part2(input: &str) -> usize {
    let regions = parse(input);

    let mut total = 1;
    for reg in regions {
        let steps = solve_region(reg);
        total *= steps;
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

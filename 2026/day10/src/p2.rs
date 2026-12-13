use std::collections::{BinaryHeap, HashSet, VecDeque};

use aocutils::cartes::dim2::dir::Direction;
use aocutils::cartes::dim2::vec::Vec2;

type Pos = Vec2<isize>;

#[derive(Debug)]
struct Region<'s> {
    pub grid: &'s [u8],
    pub grid_cols: usize,
    pub grid_rows: usize,
    pub maze_offset: isize,
    pub maze_count: isize,
    pub dists: Vec<u16>,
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
    let mut dists = vec![u16::MAX; region.len()];
    let mut q = VecDeque::new();
    for i in 0..maze_count as isize {
        let t = get_target_pos(i, maze_offset as isize);
        let idx = t.1 as usize * cols + t.0 as usize;
        dists[idx] = 0;
        q.push_back(t);
    }
    while let Some(p) = q.pop_front() {
        let d = dists[p.1 as usize * cols + p.0 as usize];
        for dir in Direction::ALL {
            let np = p + dir.step();
            let nidx = np.1 as usize * cols + np.0 as usize;
            if region[nidx] != b'#' && dists[nidx] == u16::MAX {
                dists[nidx] = d + 1;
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
    region.grid[position.1 as usize * region.grid_cols + position.0 as usize] == b'#'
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
fn all_at_target(region: &Region<'_>, positions: &[Pos; MAX_POSITIONS]) -> bool {
    positions[..region.maze_count as usize]
        .iter()
        .enumerate()
        .all(|(idx, &p)| get_target_pos(idx as isize, region.maze_offset) == p)
}

#[inline]
fn calc_dist(region: &Region<'_>, positions: &[Pos; MAX_POSITIONS]) -> usize {
    positions[..region.maze_count as usize]
        .iter()
        .fold(0, |acc, &p| {
            acc.max(region.dists[p.1 as usize * region.grid_cols + p.0 as usize] as usize)
        })
}

#[derive(PartialEq, Eq)]
struct PathState {
    positions: [Pos; MAX_POSITIONS],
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
        for i in 0..region.maze_count as usize {
            a[i] = get_start_pos(i as isize, region.maze_offset);
        }
        PathState {
            dist: calc_dist(&region, &a),
            positions: a,
            steps: 0,
        }
    };
    open_set.push(initial_positions);

    while let Some(PathState {
        positions: cpos,
        steps,
        dist,
    }) = open_set.pop()
    {
        if dist == 0 {
            return steps;
        }
        if !closed_set.insert(cpos) {
            continue;
        }

        for dir in Direction::ALL {
            let mut npos = cpos;
            move_positions(&region, &mut npos, dir, region.maze_count as usize);
            if npos != cpos && !closed_set.contains(&npos) {
                open_set.push(PathState {
                    dist: calc_dist(&region, &npos),
                    positions: npos,
                    steps: steps + 1,
                });
            }
        }
    }

    panic!("bruh wtf no path found")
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

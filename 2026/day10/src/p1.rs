use aocutils::cartes::dim2::grid::{Grid2, Pos};
use aocutils::cartes::pathing::Pathable;
use aocutils::cartes::pathing::astar::astar_oneshot;

type G = Grid2<Cell>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Cell {
    Wall,
    Target,
    Start,
    Empty,
}

impl Cell {
    pub fn from_byte(b: u8) -> Self {
        match b {
            b'@' => Self::Target,
            b'#' => Self::Wall,
            b'S' => Self::Start,
            _ => Self::Empty,
        }
    }
}

impl Pathable for Cell {
    fn can_pass(&self) -> bool {
        !matches!(self, Self::Wall)
    }
}

#[inline]
fn get_target_pos(maze_idx: isize, maze_len: isize) -> Pos {
    Pos::from((maze_len * (maze_idx + 1) - 1, maze_len - 1)) // works because maze is square
}

#[inline]
fn get_start_pos(maze_idx: isize, maze_len: isize) -> Pos {
    Pos::from((1 + maze_len * maze_idx, 1))
}

struct Region {
    grid: G,
    maze_offset: isize,
    mazes: isize,
}

struct ParseResult {
    regions: Vec<Region>,
}

fn parse_region(region: &str) -> Region {
    let grid = G::from_str_map(region, |b| Cell::from_byte(b));
    let maze_len = grid.rows() as isize;
    let maze_count = grid.cols() as isize / (maze_len - 1);
    Region {
        grid,
        maze_offset: maze_len - 1,
        mazes: maze_count,
    }
}

fn parse(input: &str) -> ParseResult {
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

    ParseResult { regions }
}
pub fn part1(input: &str) -> usize {
    let ParseResult { regions } = parse(input);

    let mut accu = 1;
    for region in regions {
        let Region {
            grid,
            maze_offset,
            mazes,
        } = region;

        let mut total_steps = 0;
        for midx in 0..mazes {
            // dbg!(&grid);
            let target = get_target_pos(midx, maze_offset);
            let start = get_start_pos(midx, maze_offset);
            let path = astar_oneshot(&grid, start, target).unwrap();
            // let vpath: Vec<_> = path.iter.collect();
            // dbg!(&vpath);
            // dbg!(path.steps);
            total_steps += path.steps - 1;
        }
        accu *= total_steps
    }
    accu
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::*;

    #[test]
    fn sample() {
        assert_eq!(part1(SAMPLE_INPUT), 48384);
    }
}

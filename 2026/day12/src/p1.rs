use std::collections::{BinaryHeap, HashMap, HashSet};

use aocutils::cartes::dim2::dir::Direction;
use aocutils::cartes::dim2::grid::{Grid2, Pos};
use aocutils::cartes::pathing::Pathable;
use aocutils::cartes::pathing::dijkstra::dijkstra_oneshot;

struct EmptylineSplit<'s> {
    bytes: &'s [u8],
    prev_idx: usize,
    idx: usize,
}

impl<'s> EmptylineSplit<'s> {
    fn from_bytes(bytes: &'s [u8]) -> Self {
        Self {
            bytes,
            idx: 0,
            prev_idx: 0,
        }
    }
}

impl<'s> Iterator for EmptylineSplit<'s> {
    type Item = &'s [u8];

    fn next(&mut self) -> Option<Self::Item> {
        if self.idx >= self.bytes.len() - 1 {
            return None;
        }

        // SAFETY:
        // 0 <= self.idx < self.bytes.len() - 1
        // We're indexing into self.bytes[self.idx] and self.bytes[self.idx + 1]
        //
        // This is being guaranteed by the conditional in the while loop
        // and the index always starting at zero
        let (mut first, mut second) = unsafe {
            (
                *self.bytes.get_unchecked(self.idx),
                *self.bytes.get_unchecked(self.idx + 1),
            )
        };
        while self.idx < self.bytes.len() - 2 && !(first == b'\n' && second == b'\n') {
            self.idx += 1;
            (first, second) = unsafe {
                (
                    *self.bytes.get_unchecked(self.idx),
                    *self.bytes.get_unchecked(self.idx + 1),
                )
            };
        }

        let result = if self.idx < self.bytes.len() - 2 {
            &self.bytes[self.prev_idx..=self.idx]
        } else {
            &self.bytes[self.prev_idx..]
        };
        self.idx += 1;
        self.prev_idx = self.idx + 1;
        Some(result)
    }
}

type MundaneGrid = Grid2<MundaneCell>;

#[derive(Clone, PartialEq, Eq)]
struct MundaneCell(bool);
impl Pathable for MundaneCell {
    fn can_pass(&self) -> bool {
        self.0
    }
}

#[cfg(not(test))]
const RoomLength: usize = 19;
#[cfg(test)]
const RoomLength: usize = 5;

const RoomCenter: usize = RoomLength / 2;
const RoomCenterI: isize = RoomCenter as isize;
type PathCost = usize;

#[derive(Debug, Default, Clone, Copy)]
struct PathCosts {
    data: [PathCost; 16],
}

impl PathCosts {
    #[inline]
    fn can_path(&self, from: usize, to: usize) -> bool {
        self.data[from * 4 + to] > 0
    }

    #[inline]
    fn path_cost(&self, from: usize, to: usize) -> PathCost {
        self.data[from * 4 + to]
    }

    #[inline]
    fn path_cost_mut(&mut self, from: usize, to: usize) -> &mut PathCost {
        &mut self.data[from * 4 + to]
    }

    fn to_char(&self) -> char {
        let ud = self.can_path(0, 1);
        let ur = self.can_path(0, 2);
        let ul = self.can_path(0, 3);
        let dr = self.can_path(1, 2);
        let dl = self.can_path(1, 3);
        let rl = self.can_path(2, 3);
        match (ud, ur, ul, dr, dl, rl) {
            (false, false, false, false, false, false) => '#',
            (true, false, false, false, false, false) => '│',
            (false, true, false, false, false, false) => '└',
            (false, false, true, false, false, false) => '┘',
            (false, false, false, true, false, false) => '┌',
            (false, false, false, false, true, false) => '┐',
            (false, false, false, false, false, true) => '─',
            (true, _, _, _, _, true) => '┼',
            (true, true, false, _, _, _) => '├',
            (true, false, true, _, _, _) => '┤',
            (false, true, true, _, _, _) => '┴',
            (_, _, _, true, true, _) => '┬',
            _ => '.',
        }
    }
}

const RecursionDepth: usize = 8 + 1;

struct RoomInfo<'s> {
    mundane: MundaneGrid,
    path_costs: [PathCosts; RecursionDepth + 1],
    computed_levels: usize,
    recurse: &'s [u8],
}

impl<'s> RoomInfo<'s> {
    #[inline]
    fn get_recurse_cell(&self, pos: Pos) -> u8 {
        self.recurse[pos.to_idx(RoomLength + 1)]
    }
}

fn display_costs(rooms: &HashMap<u8, RoomInfo<'_>>, room: u8, level: usize) {
    for &b in rooms[&room].recurse {
        if b == b'\n' {
            println!();
        } else {
            print!("{}", rooms[&b].path_costs[level - 1].to_char());
        }
    }
}

fn parse<'s>(input: &'s str) -> HashMap<u8, RoomInfo<'s>> {
    let mut map = HashMap::new();
    for room_str in input["Room ".len()..].split("\n\nRoom ") {
        let mut iter = EmptylineSplit::from_bytes(room_str.as_bytes());
        let (room_name, recur_mode, mundane_mode) = unsafe {
            (
                iter.next().unwrap_unchecked(),
                iter.next().unwrap_unchecked(),
                iter.next().unwrap_unchecked(),
            )
        };
        let room_name = room_name[1];

        let grid =
            MundaneGrid::from_str_map(unsafe { str::from_utf8_unchecked(mundane_mode) }, |c| {
                MundaneCell(c != b'#')
            });

        let mut paths = [0; 16];
        let center = Pos::from((RoomCenterI, RoomCenterI));
        for (idxa, &dira) in Direction::ALL.iter().enumerate() {
            for (idxb, &dirb) in Direction::ALL.iter().enumerate() {
                if dira == dirb {
                    continue;
                }
                let start = center + dira.step() * RoomCenterI;
                let target = center + dirb.step() * RoomCenterI;
                if let Some(p) = dijkstra_oneshot(&grid, start, target) {
                    paths[idxa * 4 + idxb] = p.steps;
                }
            }
        }
        let mut path_costs = [Default::default(); RecursionDepth + 1];
        path_costs[0] = PathCosts { data: paths };

        map.insert(
            room_name,
            RoomInfo {
                mundane: grid,
                path_costs,
                computed_levels: 0,
                recurse: recur_mode,
            },
        );
    }

    map
}

#[derive(PartialEq, Eq)]
struct BfsState {
    pos: Pos,
    enter_dir: Direction,
    cost: PathCost,
}

impl Ord for BfsState {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.cost.cmp(&other.cost).reverse() // minimize cost
    }
}
impl PartialOrd for BfsState {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&other))
    }
}

fn bfs(
    rooms: &HashMap<u8, RoomInfo<'_>>,
    room: u8,
    level: usize,
    start_dir: Direction,
    end_dir: Direction,
) -> PathCost {
    let mut open = BinaryHeap::new();
    let mut closed = HashSet::new();

    let center = Pos::from((RoomCenterI, RoomCenterI));
    let start = center + start_dir.step() * RoomCenterI;
    let target = center + end_dir.step() * RoomCenterI;
    let goal = target + end_dir.step();
    open.push(BfsState {
        pos: start,
        enter_dir: start_dir,
        cost: 0,
    });

    let oobcorner = Pos::from((RoomLength as isize - 1, RoomLength as isize - 1));
    while let Some(BfsState {
        pos: cpos,
        enter_dir: cdir,
        cost: ccost,
    }) = open.pop()
    {
        if cpos == goal {
            return ccost;
        }
        if !closed.insert((cpos, cdir)) {
            continue;
        }
        // println!("{:?} {}", cpos, ccost);

        let costs = rooms[&rooms[&room].get_recurse_cell(cpos)].path_costs[level - 1];
        for ndir in Direction::ALL {
            if ndir == cdir {
                continue;
            }

            let cost = costs.path_cost(cdir as usize, ndir as usize);
            if cost == 0 {
                continue;
            }

            let npos = ndir.step() + cpos;
            if npos != goal && npos.is_oob_inclusive(Pos::zero(), oobcorner) {
                continue;
            }

            let rndir = ndir.rot180();
            if closed.contains(&(npos, rndir)) {
                continue;
            }

            let ncost = ccost + cost;
            open.push(BfsState {
                pos: npos,
                enter_dir: rndir,
                cost: ncost,
            });
        }
    }

    0
}

pub fn part1(input: &str) -> usize {
    let mut rooms = parse(input);
    let keys: Vec<_> = rooms.keys().map(|c| *c).collect();

    for level in 1..=RecursionDepth {
        for dira in Direction::ALL {
            for dirb in Direction::ALL {
                if dira == dirb {
                    continue;
                }
                for &r in &keys {
                    // println!("Room {} Level {}", r as char, level);
                    // display_costs(&rooms, r, level);
                    let cost = bfs(&rooms, r, level, dira, dirb);
                    if cost == 0 {
                        continue;
                    }
                    *rooms.get_mut(&r).unwrap().path_costs[level]
                        .path_cost_mut(dira as usize, dirb as usize) = cost;
                }
            }
        }
    }

    rooms[&b'T'].path_costs[RecursionDepth]
        .path_cost(Direction::Left as usize, Direction::Right as usize)
        - 1
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample() {
        let input = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";
        assert_eq!(part1(input), 19472200);
    }

    #[test]
    fn elsplit() {
        let input = b"hi

hello
argh

hi mom
";
        let mut iter = EmptylineSplit::from_bytes(input);
        assert_eq!(iter.next(), Some("hi\n".as_bytes()));
        assert_eq!(iter.next(), Some("hello\nargh\n".as_bytes()));
        assert_eq!(iter.next(), Some("hi mom\n".as_bytes()));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn vis_empties() {
        let input = include_str!("input.txt");
        parse(input);
    }
}

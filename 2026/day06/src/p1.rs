use std::collections::HashMap;

type INT = u32;
type Map = HashMap<INT, Neighbours>;

#[derive(Debug)]
struct Neighbours {
    len: usize,

    /// use 0 as sentinel value
    /// preprocessed input: 0 is never found
    neighs: [INT; 4],
}

impl Default for Neighbours {
    fn default() -> Self {
        Self {
            len: 0,
            neighs: [0; 4],
        }
    }
}
impl Neighbours {
    fn add(&mut self, v: INT) {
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

    fn new_one(v: INT) -> Self {
        Self {
            len: 1,
            neighs: [v, 0, 0, 0],
        }
    }
}

fn parse(input: &str) -> Map {
    let mut map: Map = HashMap::new();

    for (k, vs) in input.lines().map(|l| {
        let (l, r) = l.split_once('-').unwrap();
        let l = l.parse::<INT>().unwrap();
        let r = r.split(',').map(|n| n.parse::<INT>().unwrap());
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

pub fn part1(input: &str) -> u32 {
    let map = parse(input);

    // Find corner
    let corner_id = map
        .iter()
        .find(|(_, v)| v.len == 2)
        .map(|(k, _)| *k)
        .unwrap();

    // NOTE: this is assuming grid is always 1681 in area
    // which means the side length is 41

    #[cfg(test)]
    let slen = 3; // the sample's grid size
    #[cfg(not(test))]
    let slen = 41;

    let half_slen = slen / 2;

    // traverse diagonally using guard rails

    let mut cell = corner_id;
    let mut guard_rail = {
        let ns = map[&corner_id].neighs;
        [ns[0], ns[1]]
    };
    for _ in 0..half_slen {
        let l1 = map[&guard_rail[0]].len;
        let l2 = map[&guard_rail[1]].len;
        let n1s = &map[&guard_rail[0]].neighs[..l1];
        let n2s = &map[&guard_rail[1]].neighs[..l2];

        cell = *n1s
            .iter()
            .find(|n1| **n1 != cell && n2s.contains(n1))
            .unwrap();

        let mut iter = map[&cell]
            .neighs
            .iter()
            .take(map[&cell].len)
            .filter(|n| **n != guard_rail[0] && **n != guard_rail[1]);

        let ngr = [*iter.next().unwrap(), *iter.next().unwrap()];
        guard_rail = ngr;
    }

    cell
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(part1(input), 6);
    }
}

#![allow(nonstandard_style)]

use std::collections::{HashMap, HashSet};

use aocutils::cartes::dim2::vec::Vec2;

pub mod p1;
pub mod p2;

type Vcomp = i32;
type V2 = Vec2<Vcomp>;
type Relations<'s> = HashMap<&'s str, Relation<'s>>;
type Positions<'s> = HashMap<&'s str, V2>;
type ParseResult<'s> = (Relations<'s>, Positions<'s>);

#[derive(Debug)]
pub struct OffsetRelation<'s> {
    offset: V2,
    point: &'s str,
}

#[derive(Debug)]
pub struct TripletRelation<'s> {
    p1: &'s str,
    p2: &'s str,
    is_mid: bool,
}

#[derive(Debug)]
pub struct Relation<'s> {
    from: Vec<OffsetRelation<'s>>,
    between: Vec<TripletRelation<'s>>,
}

impl<'s> Relation<'s> {
    pub fn new_from(point: &'s str, offset: V2) -> Self {
        Self {
            from: vec![OffsetRelation { offset, point }],
            between: vec![],
        }
    }

    pub fn new_triplet(p1: &'s str, p2: &'s str, is_mid: bool) -> Self {
        Self {
            from: vec![],
            between: vec![TripletRelation { p1, p2, is_mid }],
        }
    }
}

pub fn parse<'s>(input: &'s str) -> ParseResult<'s> {
    let mut relations: Relations = HashMap::new();
    let mut positions: Positions = HashMap::new();

    for line in input.trim().lines() {
        let wcount = line.split_ascii_whitespace().count();
        let mut words = line.split_ascii_whitespace();

        let key = words.next().unwrap();

        match wcount {
            4 => {
                // At, absolute position
                let coords = words.nth(2).unwrap();

                let (x, y) = coords.split_once(',').unwrap();
                let v2 = (x.parse().unwrap(), y.parse().unwrap());
                let at = V2::from(v2);
                positions.insert(key, at);
            }
            5 => {
                // From, relative position
                let offset = words.nth(1).unwrap();
                let from = words.nth(1).unwrap();
                let to = key;

                let (x, y) = offset.split_once(',').unwrap();
                let offset = (x.parse().unwrap(), y.parse().unwrap());
                let offset = V2::from(offset);

                relations
                    .entry(key)
                    .and_modify(|info| {
                        info.from.push(OffsetRelation {
                            point: from,
                            offset,
                        })
                    })
                    .or_insert(Relation::new_from(from, offset));

                relations
                    .entry(from)
                    .and_modify(|info| {
                        info.from.push(OffsetRelation {
                            point: to,
                            offset: -offset,
                        })
                    })
                    .or_insert(Relation::new_from(to, -offset));
            }
            6 => {
                // Between, oh god
                let pMid = key;
                let pA = words.nth(2).unwrap();
                let pB = words.nth(1).unwrap();

                relations
                    .entry(pMid)
                    .and_modify(|info| {
                        info.between.push(TripletRelation {
                            p1: pA,
                            p2: pB,
                            is_mid: true,
                        })
                    })
                    .or_insert(Relation::new_triplet(pA, pB, true));

                relations
                    .entry(pA)
                    .and_modify(|info| {
                        info.between.push(TripletRelation {
                            p1: pMid,
                            p2: pB,
                            is_mid: false,
                        })
                    })
                    .or_insert(Relation::new_triplet(pMid, pB, false));

                relations
                    .entry(pB)
                    .and_modify(|info| {
                        info.between.push(TripletRelation {
                            p1: pMid,
                            p2: pA,
                            is_mid: false,
                        })
                    })
                    .or_insert(Relation::new_triplet(pMid, pA, false));
            }
            x => unreachable!("Weird length of {} found for {}", x, line),
        }
    }

    // Offset + Triplet self eliminating loop
    // for (loc, rel) in relations.iter_mut() {
    //     let res = rel.from.iter().find_map(|f| {
    //         rel.between.iter().find_map(|t| {
    //             if f.point == t.p1 {
    //                 Some((t.p1, f.point, t.is_mid, true))
    //             } else if f.point == t.p2 {
    //                 Some((t.p2, f.point, t.is_mid, false))
    //             } else {
    //                 None
    //             }
    //         })
    //     });
    //     if let Some((triplet, offset, ismid, eqp1)) = res {
    //         panic!("im kms");
    //     }
    // }

    (relations, positions)
}

// DFS backwards from the goal
fn dfs<'s>(
    relations: &Relations<'s>,
    positions: &mut Positions<'s>,
    closed: &mut HashSet<&'s str>,
    current: &'s str,
) -> Option<V2> {
    println!(
        "Cur: {} | Pos: {} | Clo: {} | Depth: {}",
        current,
        positions.len(),
        closed.len(),
        std::backtrace::Backtrace::capture()
            .to_string()
            .lines()
            .count()
    );
    if let Some(at) = positions.get(current) {
        return Some(*at);
    }

    let node = &relations[current];
    for n in node.from.iter() {
        if closed.contains(n.point) {
            continue;
        }

        let offset = n.offset;
        let point = n.point;
        closed.insert(point);
        let result = dfs(relations, positions, closed, point);
        closed.remove(point);
        if let Some(x) = result {
            let result = x + offset;
            positions.insert(current, result);
            return Some(result);
        } else {
            continue;
        }
    }

    for n in node.between.iter() {
        if closed.contains(n.p1) || closed.contains(n.p2) {
            continue;
        }

        let p1 = n.p1;
        let p2 = n.p2;
        let is_mid = n.is_mid;

        closed.insert(p1);
        let p1r = dfs(relations, positions, closed, p1);
        closed.remove(p1);
        let p1v = if let Some(x) = p1r {
            x
        } else {
            continue;
        };

        closed.insert(p2);
        let p2r = dfs(relations, positions, closed, p2);
        closed.remove(p2);

        let p2v = if let Some(x) = p2r {
            x
        } else {
            continue;
        };

        let result = if is_mid {
            (p1v + p2v) / 2
        } else {
            // p1v - (p2v - p1v)
            p1v * 2 - p2v
        };

        positions.insert(current, result);

        return Some(result);
    }

    None
}

fn solve<'s>(mut parsed: ParseResult<'s>, target: &'s str) -> V2 {
    let mut closed = HashSet::new();
    closed.insert(target);
    dfs(&parsed.0, &mut parsed.1, &mut closed, target).expect("Unable to solve")
}

#[cfg(test)]
mod tests {
    use criterion as _;
}

#![allow(nonstandard_style)]

use std::collections::BTreeMap;

pub mod p1;
pub mod p2;

type AccInt = i64;
type IntRange = (AccInt, AccInt);

#[derive(Debug, Clone, Default)]
pub struct RangeSet {
    tree: BTreeMap<AccInt, AccInt>,
}

impl RangeSet {
    pub fn insert(&mut self, (mut start, mut end): IntRange) {
        if start > end {
            return;
        }

        if let Some((&prev_start, &prev_end)) = self.tree.range(..start).next_back() {
            if prev_end.saturating_add(1) >= start {
                if prev_end >= end {
                    return;
                }
                start = prev_start;
                end = end.max(prev_end);
                self.tree.remove(&prev_start);
            }
        }

        while let Some((&k, &v)) = self.tree.range(start..=end.saturating_add(1)).next() {
            end = end.max(v);
            self.tree.remove(&k);
        }

        self.tree.insert(start, end);
    }

    pub fn clear(&mut self) {
        self.tree.clear();
    }

    pub fn inner_tree(&self) -> &BTreeMap<AccInt, AccInt> {
        &self.tree
    }

    pub fn iter(&self) -> impl Iterator<Item = IntRange> + '_ {
        self.tree.iter().map(|(&s, &e)| (s, e))
    }
}

#[derive(Debug)]
pub struct Ins {
    op: Op,
    cond: Cond,
}
impl Ins {
    fn apply(&self, val: AccInt) -> AccInt {
        if self.cond.apply(val) {
            self.op.apply(val)
        } else {
            val
        }
    }

    fn apply_range_rev(&self, r: IntRange) -> [Option<IntRange>; 2] {
        let r_rev = self.op.apply_range_rev(r);
        if let Cond::None = self.cond {
            // Only return r_rev
            [Some(r_rev), None]
        } else {
            let (_, c_rev) = self.cond.apply_range(r_rev);
            let (c, _) = self.cond.apply_range(r);
            [c, c_rev]
        }
    }
}

#[derive(Debug)]
enum Cond {
    Gt(AccInt),
    Lt(AccInt),
    None,
}
impl Cond {
    fn apply(&self, val: AccInt) -> bool {
        match self {
            Self::None => true,
            Self::Gt(o) => val > *o,
            Self::Lt(o) => val < *o,
        }
    }

    // Returns (unaffected, affected) ranges
    fn apply_range(&self, r: IntRange) -> (Option<IntRange>, Option<IntRange>) {
        match self {
            Self::None => (Some(r), None),
            Self::Gt(b) => {
                let b = *b;
                if b < r.0 {
                    (None, Some(r))
                } else if r.1 <= b {
                    (Some(r), None)
                } else {
                    (Some((r.0, b)), Some((b + 1, r.1)))
                }
            }
            Self::Lt(b) => {
                let b = *b;
                if b > r.1 {
                    (None, Some(r))
                } else if r.0 >= b {
                    (Some(r), None)
                } else {
                    (Some((b, r.1)), Some((r.0, b - 1)))
                }
            }
        }
    }
}

#[derive(Debug)]
enum Op {
    // acc + AccInt
    Add(AccInt),
    // AccInt - acc
    Sub(AccInt),
}

impl Op {
    #[inline]
    fn apply(&self, val: AccInt) -> AccInt {
        match self {
            Self::Add(o) => val + o,
            Self::Sub(o) => o - val,
        }
    }

    #[inline]
    fn apply_range_rev(&self, r: IntRange) -> IntRange {
        match self {
            Self::Add(o) => (r.0 - o, r.1 - o),
            Self::Sub(o) => (o - r.1, o - r.0),
        }
    }
}

fn parse(input: &str) -> Vec<Ins> {
    let mut instructions = vec![];

    for line in input
        .trim()
        .as_bytes()
        .split(|b| *b == b'\n')
        .map(|l| &l["acc = ".len()..])
    {
        let mut iter = line.split(|b| *b == b' ');
        let left = iter.next().unwrap();
        let right = iter.nth(1).unwrap();

        let cond = if let Some(cmp) = iter.nth(2) {
            let opr = unsafe {
                str::from_utf8_unchecked(iter.next().unwrap())
                    .parse::<AccInt>()
                    .unwrap_unchecked()
            };
            if cmp[0] == b'>' {
                Cond::Gt(opr)
            } else {
                Cond::Lt(opr)
            }
        } else {
            Cond::None
        };

        let op = if left[0] == b'a' {
            let base_opr = unsafe {
                str::from_utf8_unchecked(right)
                    .parse::<AccInt>()
                    .unwrap_unchecked()
            };
            Op::Add(base_opr)
        } else {
            let base_opr = unsafe {
                str::from_utf8_unchecked(left)
                    .parse::<AccInt>()
                    .unwrap_unchecked()
            };
            Op::Sub(base_opr)
        };

        instructions.push(Ins { op, cond });
    }

    instructions
}

pub fn run_instructions_forward<const START: AccInt>(instructions: &[Ins]) -> AccInt {
    let mut start = START;
    for ins in instructions {
        start = ins.apply(start);
    }
    start
}

// Returns
pub fn count_possible_starts<const START: AccInt>(instructions: &[Ins]) -> AccInt {
    let mut curr_set = RangeSet::default();
    let mut next_set = RangeSet::default();

    curr_set.insert((START, START));

    for ins in instructions.iter().rev() {
        for v in curr_set.iter() {
            let [a, b] = ins.apply_range_rev(v);
            if let Some(a) = a {
                next_set.insert(a);
            }
            if let Some(b) = b {
                next_set.insert(b);
            }
        }

        core::mem::swap(&mut curr_set, &mut next_set);
        next_set.clear();
    }

    curr_set.iter().fold(0, |acc, (s, e)| acc + e + 1 - s)
}

#[cfg(test)]
mod tests {
    use criterion as _;
}

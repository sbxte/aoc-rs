use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Neg, Not};

use crate::cartes::dim2::vec::Vec2;
use crate::num::{One, Zero};

#[derive(Debug, Hash, PartialEq, Eq, Clone, Copy)]
#[repr(u8)]
pub enum Direction {
    Up = 0,
    Down = 1,
    Right = 2,
    Left = 3,
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Right, Self::Left];

    /// 90 degrees CCW
    #[inline]
    pub const fn rot90(self) -> Self {
        use self::Direction::*;
        match self {
            Up => Left,
            Left => Down,
            Down => Right,
            Right => Up,
        }
    }

    /// 90 degrees CW
    #[inline]
    pub const fn rot270(self) -> Self {
        use self::Direction::*;
        match self {
            Up => Right,
            Right => Down,
            Down => Left,
            Left => Up,
        }
    }

    /// 180 degrees
    #[inline]
    pub const fn rot180(self) -> Self {
        use self::Direction::*;
        match self {
            Up => Down,
            Down => Up,
            Right => Left,
            Left => Right,
        }
    }

    #[inline]
    pub fn iter_all() -> impl Iterator<Item = Self> {
        Self::ALL.into_iter()
    }

    #[inline]
    pub fn step<N>(self) -> Vec2<N>
    where
        N: Neg<Output = N> + One + Zero,
    {
        use self::Direction::*;
        match self {
            Up => Vec2(N::zero(), -N::one()),
            Down => Vec2(N::zero(), N::one()),
            Right => Vec2(N::one(), N::zero()),
            Left => Vec2(-N::one(), N::zero()),
        }
    }

    #[inline]
    pub fn from_vec2<N>(v: &Vec2<N>) -> Option<Self>
    where
        N: PartialOrd + Zero,
    {
        use self::Direction::*;
        if v.0 == N::zero() {
            if v.1 > N::zero() {
                return Some(Down);
            } else if v.1 < N::zero() {
                return Some(Up);
            }
        } else if v.1 == N::zero() {
            if v.0 > N::zero() {
                return Some(Right);
            } else if v.0 < N::zero() {
                return Some(Left);
            }
        }
        None
    }
}

/// Compact 4-bit bitset of [`Direction`]s.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct DirSet(u8);

impl DirSet {
    pub const EMPTY: Self = Self(0);
    pub const ALL: Self = Self(0b1111);

    #[inline]
    pub const fn from_dir(d: Direction) -> Self {
        Self(1 << (d as u8))
    }

    #[inline]
    pub const fn from_bits(bits: u8) -> Self {
        Self(bits & 0b1111)
    }

    #[inline]
    pub const fn bits(self) -> u8 {
        self.0
    }

    #[inline]
    pub const fn contains(self, d: Direction) -> bool {
        (self.0 & (1 << (d as u8))) != 0
    }

    #[inline]
    pub const fn insert(&mut self, d: Direction) {
        self.0 |= 1 << (d as u8);
    }

    #[inline]
    pub const fn remove(&mut self, d: Direction) {
        self.0 &= !(1 << (d as u8));
    }

    #[inline]
    pub const fn len(self) -> u32 {
        self.0.count_ones()
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[inline]
    pub const fn complement(self) -> Self {
        Self(!self.0 & 0b1111)
    }

    #[inline]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    #[inline]
    pub const fn intersection(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    #[inline]
    pub const fn iter(self) -> DirSetIter {
        DirSetIter(self.0)
    }
}

impl From<Direction> for DirSet {
    #[inline]
    fn from(d: Direction) -> Self {
        Self::from_dir(d)
    }
}

impl BitOr for DirSet {
    type Output = Self;

    #[inline]
    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

impl BitOrAssign for DirSet {
    #[inline]
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitAnd for DirSet {
    type Output = Self;

    #[inline]
    fn bitand(self, rhs: Self) -> Self::Output {
        self.intersection(rhs)
    }
}

impl BitAndAssign for DirSet {
    #[inline]
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl Not for DirSet {
    type Output = Self;

    #[inline]
    fn not(self) -> Self::Output {
        self.complement()
    }
}

impl IntoIterator for DirSet {
    type Item = Direction;
    type IntoIter = DirSetIter;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

pub struct DirSetIter(u8);

impl Iterator for DirSetIter {
    type Item = Direction;

    #[inline]
    fn next(&mut self) -> Option<Direction> {
        if self.0 == 0 {
            return None;
        }
        let bit = self.0.trailing_zeros() as u8;
        self.0 &= self.0 - 1;
        // SAFETY: DirSet invariant guarantees only bits 0..4 are ever set,
        // matching Direction's #[repr(u8)] discriminants 0..4.
        Some(unsafe { core::mem::transmute::<u8, Direction>(bit) })
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.0.count_ones() as usize;
        (n, Some(n))
    }
}

impl ExactSizeIterator for DirSetIter {}
impl core::iter::FusedIterator for DirSetIter {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirset_ops_and_iter() {
        let mut s = DirSet::EMPTY;
        assert!(s.is_empty());
        assert_eq!(s.len(), 0);

        s.insert(Direction::Down);
        s.insert(Direction::Left);
        assert!(s.contains(Direction::Down));
        assert!(s.contains(Direction::Left));
        assert!(!s.contains(Direction::Up));
        assert_eq!(s.len(), 2);

        let items: Vec<_> = s.iter().collect();
        assert_eq!(items, vec![Direction::Down, Direction::Left]);

        let comp: Vec<_> = (!s).iter().collect();
        assert_eq!(comp, vec![Direction::Up, Direction::Right]);

        s.remove(Direction::Down);
        assert_eq!(s.iter().collect::<Vec<_>>(), vec![Direction::Left]);
    }
}

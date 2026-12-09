use std::ops::Neg;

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

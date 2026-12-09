use std::ops::{Index, IndexMut};

use crate::cartes::{dim2::vec::Vec2, grid::Grid};
/// Position types should be [Negateable][::std::ops::Neg]
pub type Pos = Vec2<isize>;

impl Pos {
    #[inline]
    pub fn from_idx(idx: usize, cols: usize) -> Self {
        Vec2((idx % cols) as isize, (idx / cols) as isize)
    }

    #[inline]
    pub fn to_idx(self, cols: usize) -> usize {
        (self.1 * cols as isize + self.0) as usize
    }
}
impl crate::cartes::pos::Pos for Pos {
    type N = isize;

    #[inline]
    fn taxicab_dst(self, other: Self) -> Self::N {
        let x = other.0.abs_diff(self.0);
        let y = other.1.abs_diff(self.1);
        (x + y) as isize
    }

    #[inline]
    fn euclid_dst_sq(self, other: Self) -> Self::N {
        let x = other.0 - self.0;
        let y = other.1 - self.1;
        x * x + y * y
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Default)]
/// 2-dimensional grid with bounds `(0,0)..(cols,rows)`
pub struct Grid2<C> {
    pub(crate) data: Vec<C>,
    pub cols: usize,
    pub rows: usize,
}
impl<C> Grid2<C> {
    #[inline]
    pub fn from_raw(data: Vec<C>, cols: usize, rows: usize) -> Self {
        assert_eq!(data.len(), cols * rows);

        Self { data, cols, rows }
    }
}

impl<C> Grid for Grid2<C>
where
    C: Eq,
{
    type Pos = Pos;
    type Cell = C;

    #[inline]
    fn contains_pos(&self, pos: Pos) -> bool {
        // Works because signed negative gets wrapped around from usize::MAX
        // so they'll be somewhere in isize::MAX..usize::MAX
        // And Rust Vec len cannot exceed isize::MAX anyways, so we're safe
        // to use this trick
        (pos.0 as usize) < self.cols && (pos.1 as usize) < self.rows
    }

    #[inline]
    unsafe fn get_cell_unchecked(&self, pos: Self::Pos) -> &Self::Cell {
        unsafe { self.data.get_unchecked(pos.to_idx(self.cols)) }
    }

    #[inline]
    unsafe fn get_cell_mut_unchecked(&mut self, pos: Self::Pos) -> &mut Self::Cell {
        unsafe { self.data.get_unchecked_mut(pos.to_idx(self.cols)) }
    }

    fn get_neighbours_adj(&self, pos: Self::Pos) -> impl Iterator<Item = &Self::Cell> {
        [
            self.get_cell(pos + From::from((1, 0))),
            self.get_cell(pos + From::from((-1, 0))),
            self.get_cell(pos + From::from((0, 1))),
            self.get_cell(pos + From::from((0, -1))),
        ]
        .into_iter()
        .flatten()
    }

    fn get_neighbours_adj_pos(&self, pos: Self::Pos) -> impl Iterator<Item = Self::Pos> {
        [
            pos + From::from((1, 0)),
            pos + From::from((-1, 0)),
            pos + From::from((0, 1)),
            pos + From::from((0, -1)),
        ]
        .into_iter()
        .filter(|pos| self.contains_pos(*pos))
    }

    fn get_neighbours_full(&self, pos: Self::Pos) -> impl Iterator<Item = &Self::Cell> {
        [
            self.get_cell(pos + From::from((1, 0))),
            self.get_cell(pos + From::from((-1, 0))),
            self.get_cell(pos + From::from((0, 1))),
            self.get_cell(pos + From::from((0, -1))),
            self.get_cell(pos + From::from((1, 1))),
            self.get_cell(pos + From::from((-1, 1))),
            self.get_cell(pos + From::from((1, -1))),
            self.get_cell(pos + From::from((-1, -1))),
        ]
        .into_iter()
        .flatten()
    }

    fn get_neighbours_full_pos(&self, pos: Self::Pos) -> impl Iterator<Item = Self::Pos> {
        [
            pos + From::from((1, 0)),
            pos + From::from((-1, 0)),
            pos + From::from((0, 1)),
            pos + From::from((0, -1)),
            pos + From::from((1, 1)),
            pos + From::from((-1, 1)),
            pos + From::from((1, -1)),
            pos + From::from((-1, -1)),
        ]
        .into_iter()
        .filter(|pos| self.contains_pos(*pos))
    }

    fn map<F, T>(self, f: F) -> impl Grid<Pos = Self::Pos, Cell = T>
    where
        F: Fn(Self::Cell) -> T,
        T: Eq,
    {
        let mut data: Vec<T> = Vec::with_capacity(self.data.len());
        for d in self.data {
            data.push(f(d));
        }
        Grid2 {
            data,
            cols: self.cols,
            rows: self.rows,
        }
    }
}
impl<C> Index<Pos> for Grid2<C>
where
    C: Eq,
    Self: Grid,
{
    type Output = C;
    fn index(&self, index: Pos) -> &Self::Output {
        &self.data[index.to_idx(self.cols)]
    }
}
impl<C> IndexMut<Pos> for Grid2<C>
where
    C: Eq,
    Self: Grid,
{
    fn index_mut(&mut self, index: Pos) -> &mut Self::Output {
        &mut self.data[index.to_idx(self.cols)]
    }
}

impl<C> Grid2<C>
where
    C: Eq,
    Self: Grid,
{
    /// Parses string input including newlines as a grid cell
    pub fn from_str_1<F>(s: &str, p: F) -> Self
    where
        F: Copy + Fn(u8) -> C,
    {
        if s.is_empty() {
            return Self {
                data: vec![],
                cols: 0,
                rows: 0,
            };
        }

        let mut data = s.bytes().map(p).collect::<Vec<_>>();
        data.push(p(b'\n'));
        Self {
            data,
            cols: s
                .lines()
                .next()
                .expect("input string must have at least one line")
                .len()
                + 1,
            rows: s.lines().count(),
        }
    }

    /// Parses string input where every byte on each line maps to a cell.
    ///
    /// Single-pass, preallocated, and expects rectangular lines (no internal whitespace filtering).
    pub fn from_str_map<F>(s: &str, mut p: F) -> Self
    where
        F: FnMut(u8) -> C,
    {
        let mut lines = s.lines();
        let Some(first) = lines.next() else {
            return Self {
                data: vec![],
                cols: 0,
                rows: 0,
            };
        };

        let cols = first.len();
        let est_rows = (s.len() + 1) / (cols + 1);
        let mut data = Vec::with_capacity(cols * est_rows.max(1));
        data.extend(first.bytes().map(&mut p));
        let mut rows = 1;
        for line in lines {
            debug_assert_eq!(line.len(), cols);
            data.extend(line.bytes().map(&mut p));
            rows += 1;
        }

        Self { data, cols, rows }
    }

    /// Parses string input ignoring ASCII whitespace while using a filter map function
    ///
    /// If `p` returns `None`, the char is filtered out
    /// otherwise for `let Some(x) = p`, x is used
    pub fn from_str_2<F>(s: &str, mut p: F) -> Self
    where
        F: FnMut(u8) -> Option<C>,
    {
        let mut lines = s.lines();
        let Some(first) = lines.next() else {
            return Self {
                data: vec![],
                cols: 0,
                rows: 0,
            };
        };

        let cols = first.len();
        let est_rows = (s.len() + 1) / (cols + 1);
        let mut data = Vec::with_capacity(cols * est_rows.max(1));
        data.extend(
            first
                .bytes()
                .filter(|b| !b.is_ascii_whitespace())
                .filter_map(&mut p),
        );
        let mut rows = 1;
        for line in lines {
            data.extend(
                line.bytes()
                    .filter(|b| !b.is_ascii_whitespace())
                    .filter_map(&mut p),
            );
            rows += 1;
        }

        Self { data, cols, rows }
    }

    pub fn new_fill_with<F>(f: F, cols: usize, rows: usize) -> Self
    where
        F: Fn() -> C,
    {
        let mut data = Vec::with_capacity(cols * rows);
        for _ in 0..cols * rows {
            data.push(f());
        }
        Self { data, cols, rows }
    }

    /// # Safety
    /// `idx` must be within bounds of the internal grid vector
    pub unsafe fn get_unchecked(&self, idx: usize) -> &C {
        unsafe { self.data.get_unchecked(idx) }
    }

    /// # Safety
    /// `idx` must be within bounds of the internal grid vector
    pub unsafe fn swap_idx_unchecked(&mut self, src: usize, dst: usize) {
        unsafe {
            let s = self.data.as_mut_ptr().add(src);
            let d = self.data.as_mut_ptr().add(dst);
            std::ptr::swap(s, d);
        }
    }

    pub fn swap_idx(&mut self, src: usize, dst: usize) {
        self.data.swap(src, dst);
    }

    pub fn as_slice(&self) -> &[C] {
        &self.data
    }

    pub fn iter<'g>(&'g self) -> Grid2Iterator<'g, C> {
        Grid2Iterator {
            iter: self.data.iter(),
            cols: self.cols as isize,
            x: 0,
            y: 0,
        }
    }

    pub fn iter_mut<'g>(&'g mut self) -> Grid2MutIterator<'g, C> {
        Grid2MutIterator {
            iter: self.data.iter_mut(),
            cols: self.cols as isize,
            x: 0,
            y: 0,
        }
    }
}

impl<T> Grid2<T>
where
    T: std::fmt::Display,
{
    pub fn print_display(&self) {
        println!();
        for r in 0..self.rows {
            for c in 0..self.cols {
                print!("{}", self.data[r * self.cols + c]);
            }
            println!();
        }
    }
}

impl<T> AsRef<[T]> for Grid2<T> {
    fn as_ref(&self) -> &[T] {
        &self.data
    }
}

impl<T> AsMut<[T]> for Grid2<T> {
    fn as_mut(&mut self) -> &mut [T] {
        &mut self.data
    }
}

pub struct Grid2Iterator<'g, T> {
    iter: core::slice::Iter<'g, T>,
    cols: isize,
    x: isize,
    y: isize,
}

impl<'g, T> Iterator for Grid2Iterator<'g, T>
where
    T: Eq,
{
    type Item = (Pos, &'g T);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let cell = self.iter.next()?;
        let pos = Pos::from((self.x, self.y));
        self.x += 1;
        if self.x == self.cols {
            self.x = 0;
            self.y += 1;
        }
        Some((pos, cell))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'g, T> ExactSizeIterator for Grid2Iterator<'g, T> where T: Eq {}
impl<'g, T> ::core::iter::FusedIterator for Grid2Iterator<'g, T> where T: Eq {}

pub struct Grid2MutIterator<'g, T> {
    iter: core::slice::IterMut<'g, T>,
    cols: isize,
    x: isize,
    y: isize,
}

impl<'g, T> Iterator for Grid2MutIterator<'g, T>
where
    T: Eq,
{
    type Item = (Pos, &'g mut T);

    fn next(&mut self) -> Option<Self::Item> {
        let cell = self.iter.next()?;
        let pos = Pos::from((self.x, self.y));
        self.x += 1;
        if self.x == self.cols {
            self.x = 0;
            self.y += 1;
        }
        Some((pos, cell))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'g, T> ExactSizeIterator for Grid2MutIterator<'g, T> where T: Eq {}
impl<'g, T> ::core::iter::FusedIterator for Grid2MutIterator<'g, T> where T: Eq {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iter() {
        let grid = Grid2 {
            data: vec![1, 2, 3, 4],
            rows: 2,
            cols: 2,
        };

        let mut iter = grid.iter();
        assert_eq!(iter.next(), Some((Vec2::from((0, 0)), &1)));
        assert_eq!(iter.next(), Some((Vec2::from((1, 0)), &2)));
        assert_eq!(iter.next(), Some((Vec2::from((0, 1)), &3)));
        assert_eq!(iter.next(), Some((Vec2::from((1, 1)), &4)));
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn iter_size_hint() {
        let grid = Grid2 {
            data: vec![1, 2, 3, 4],
            rows: 2,
            cols: 2,
        };
        let mut iter = grid.iter();
        assert_eq!(iter.size_hint(), (4, Some(4)));
        iter.next();
        assert_eq!(iter.size_hint(), (3, Some(3)));
        iter.next();
        assert_eq!(iter.size_hint(), (2, Some(2)));
        iter.next();
        assert_eq!(iter.size_hint(), (1, Some(1)));
        iter.next();
        assert_eq!(iter.size_hint(), (0, Some(0)));
        iter.next();
        assert_eq!(iter.size_hint(), (0, Some(0)));
        iter.next();
        assert_eq!(iter.size_hint(), (0, Some(0)));
        iter.next();
        assert_eq!(iter.size_hint(), (0, Some(0)));
    }
}

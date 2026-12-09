use core::marker::PhantomData;
use std::ops::{Index, IndexMut};

use crate::cartes::{dim2::dir::Direction, dim2::vec::Vec2, grid::Grid};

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

/// Dimension descriptor for [`Grid2`], allowing either runtime ([`DynSize`])
/// or compile-time ([`FixedSize`]) dimensions without duplicating grid implementations.
pub trait GridSize: Copy + Eq {
    fn cols(self) -> usize;
    fn rows(self) -> usize;
}

/// Runtime `(cols, rows)` dimensions for [`Grid2`].
#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub struct DynSize {
    pub cols: usize,
    pub rows: usize,
}

impl GridSize for DynSize {
    #[inline]
    fn cols(self) -> usize {
        self.cols
    }

    #[inline]
    fn rows(self) -> usize {
        self.rows
    }
}

/// Zero-sized compile-time `(COLS, ROWS)` dimensions for [`FixedGrid2`].
#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub struct FixedSize<const COLS: usize, const ROWS: usize>;

impl<const COLS: usize, const ROWS: usize> GridSize for FixedSize<COLS, ROWS> {
    #[inline]
    fn cols(self) -> usize {
        COLS
    }

    #[inline]
    fn rows(self) -> usize {
        ROWS
    }
}

/// 2-dimensional grid with bounds `(0,0)..(cols,rows)`.
///
/// Storage `S` defaults to `Vec<C>` (can also be `[C; N]` or `Box<[C]>`),
/// and dimension descriptor `D` defaults to [`DynSize`] (or [`FixedSize`] via [`FixedGrid2`]).
#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub struct Grid2<C, S = Vec<C>, D = DynSize> {
    pub(crate) data: S,
    pub(crate) size: D,
    _marker: PhantomData<C>,
}

/// 2D grid with compile-time fixed dimensions `COLS x ROWS`.
pub type FixedGrid2<C, const COLS: usize, const ROWS: usize, S = Vec<C>> =
    Grid2<C, S, FixedSize<COLS, ROWS>>;

impl<C, S, D> Grid2<C, S, D>
where
    S: AsRef<[C]>,
    D: GridSize,
{
    #[inline]
    pub fn from_storage_sized(data: S, size: D) -> Self {
        assert_eq!(data.as_ref().len(), size.cols() * size.rows());
        Self {
            data,
            size,
            _marker: PhantomData,
        }
    }

    #[inline]
    pub fn cols(&self) -> usize {
        self.size.cols()
    }

    #[inline]
    pub fn rows(&self) -> usize {
        self.size.rows()
    }

    #[inline]
    pub fn pos_to_idx(&self, pos: Pos) -> usize {
        pos.to_idx(self.size.cols())
    }

    #[inline]
    pub fn idx_to_pos(&self, idx: usize) -> Pos {
        Pos::from_idx(idx, self.size.cols())
    }

    #[inline]
    pub fn step_idx(&self, idx: usize, dir: Direction) -> usize {
        let cols = self.size.cols();
        match dir {
            Direction::Up => idx - cols,
            Direction::Down => idx + cols,
            Direction::Right => idx + 1,
            Direction::Left => idx - 1,
        }
    }

    /// # Safety
    /// `idx` must be within bounds of the internal grid storage
    #[inline]
    pub unsafe fn get_unchecked(&self, idx: usize) -> &C {
        unsafe { self.data.as_ref().get_unchecked(idx) }
    }

    #[inline]
    pub fn as_slice(&self) -> &[C] {
        self.data.as_ref()
    }

    #[inline]
    pub fn iter<'g>(&'g self) -> Grid2Iterator<'g, C> {
        Grid2Iterator {
            iter: self.data.as_ref().iter(),
            cols: self.size.cols() as isize,
            x: 0,
            y: 0,
        }
    }
}

impl<C, S, D> Grid2<C, S, D>
where
    S: AsRef<[C]> + AsMut<[C]>,
    D: GridSize,
{
    /// # Safety
    /// `idx` must be within bounds of the internal grid storage
    #[inline]
    pub unsafe fn get_unchecked_mut(&mut self, idx: usize) -> &mut C {
        unsafe { self.data.as_mut().get_unchecked_mut(idx) }
    }

    /// # Safety
    /// `src` and `dst` must be within bounds of the internal grid storage
    #[inline]
    pub unsafe fn swap_idx_unchecked(&mut self, src: usize, dst: usize) {
        unsafe {
            let ptr = self.data.as_mut().as_mut_ptr();
            std::ptr::swap(ptr.add(src), ptr.add(dst));
        }
    }

    #[inline]
    pub fn swap_idx(&mut self, src: usize, dst: usize) {
        self.data.as_mut().swap(src, dst);
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [C] {
        self.data.as_mut()
    }

    #[inline]
    pub fn iter_mut<'g>(&'g mut self) -> Grid2MutIterator<'g, C> {
        Grid2MutIterator {
            iter: self.data.as_mut().iter_mut(),
            cols: self.size.cols() as isize,
            x: 0,
            y: 0,
        }
    }
}

impl<C, S> Grid2<C, S, DynSize>
where
    S: AsRef<[C]>,
{
    #[inline]
    pub fn from_storage(data: S, cols: usize, rows: usize) -> Self {
        Self::from_storage_sized(data, DynSize { cols, rows })
    }
}

impl<C> Grid2<C, Vec<C>, DynSize> {
    #[inline]
    pub fn from_raw(data: Vec<C>, cols: usize, rows: usize) -> Self {
        Self::from_storage(data, cols, rows)
    }

    /// Parses string input including newlines as a grid cell
    pub fn from_str_1<F>(s: &str, p: F) -> Self
    where
        F: Copy + Fn(u8) -> C,
    {
        if s.is_empty() {
            return Self {
                data: vec![],
                size: DynSize { cols: 0, rows: 0 },
                _marker: PhantomData,
            };
        }

        let mut data = s.bytes().map(p).collect::<Vec<_>>();
        data.push(p(b'\n'));
        let cols = s
            .lines()
            .next()
            .expect("input string must have at least one line")
            .len()
            + 1;
        let rows = s.lines().count();
        Self {
            data,
            size: DynSize { cols, rows },
            _marker: PhantomData,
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
                size: DynSize { cols: 0, rows: 0 },
                _marker: PhantomData,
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

        Self {
            data,
            size: DynSize { cols, rows },
            _marker: PhantomData,
        }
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
                size: DynSize { cols: 0, rows: 0 },
                _marker: PhantomData,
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

        Self {
            data,
            size: DynSize { cols, rows },
            _marker: PhantomData,
        }
    }

    pub fn new_fill_with<F>(mut f: F, cols: usize, rows: usize) -> Self
    where
        F: FnMut() -> C,
    {
        let mut data = Vec::with_capacity(cols * rows);
        for _ in 0..cols * rows {
            data.push(f());
        }
        Self {
            data,
            size: DynSize { cols, rows },
            _marker: PhantomData,
        }
    }
}

impl<C, const N: usize> Grid2<C, [C; N], DynSize> {
    #[inline]
    pub fn from_array(data: [C; N], cols: usize, rows: usize) -> Self {
        Self::from_storage(data, cols, rows)
    }
}

impl<C, const COLS: usize, const ROWS: usize, S> FixedGrid2<C, COLS, ROWS, S>
where
    S: AsRef<[C]>,
{
    pub const COLS: usize = COLS;
    pub const ROWS: usize = ROWS;
    pub const LEN: usize = COLS * ROWS;

    #[inline]
    pub fn from_fixed_storage(data: S) -> Self {
        Self::from_storage_sized(data, FixedSize)
    }
}

impl<C, const COLS: usize, const ROWS: usize, const N: usize> FixedGrid2<C, COLS, ROWS, [C; N]> {
    #[inline]
    pub const fn from_fixed_array(data: [C; N]) -> Self {
        const { assert!(N == COLS * ROWS) };
        Self {
            data,
            size: FixedSize,
            _marker: PhantomData,
        }
    }
}

impl<C, const COLS: usize, const ROWS: usize> FixedGrid2<C, COLS, ROWS, Vec<C>> {
    pub fn from_str_fixed<F>(s: &str, p: F) -> Self
    where
        F: FnMut(u8) -> C,
    {
        let g = Grid2::from_str_map(s, p);
        assert_eq!((g.cols(), g.rows()), (COLS, ROWS));
        Self::from_fixed_storage(g.data)
    }

    /// Parses a `(COLS - 2) x (ROWS - 2)` string grid with a 1-cell `pad` border into `COLS x ROWS`.
    pub fn from_str_fixed_padded<F>(s: &str, pad: C, p: F) -> Self
    where
        C: Clone,
        F: FnMut(u8) -> C,
    {
        let g = PaddedGrid2::from_str_padded(s, pad, p);
        assert_eq!((g.inner.cols(), g.inner.rows()), (COLS, ROWS));
        Self::from_fixed_storage(g.inner.data)
    }
}

impl<C, S, D> Grid for Grid2<C, S, D>
where
    C: Eq,
    S: AsRef<[C]> + AsMut<[C]> + IntoIterator<Item = C> + Eq,
    D: GridSize,
{
    type Pos = Pos;
    type Cell = C;

    #[inline]
    fn contains_pos(&self, pos: Pos) -> bool {
        // Works because signed negative gets wrapped around from usize::MAX
        // so they'll be somewhere in isize::MAX..usize::MAX
        // And Rust Vec len cannot exceed isize::MAX anyways, so we're safe
        // to use this trick
        (pos.0 as usize) < self.size.cols() && (pos.1 as usize) < self.size.rows()
    }

    #[inline]
    unsafe fn get_cell_unchecked(&self, pos: Self::Pos) -> &Self::Cell {
        unsafe {
            self.data
                .as_ref()
                .get_unchecked(pos.to_idx(self.size.cols()))
        }
    }

    #[inline]
    unsafe fn get_cell_mut_unchecked(&mut self, pos: Self::Pos) -> &mut Self::Cell {
        unsafe {
            self.data
                .as_mut()
                .get_unchecked_mut(pos.to_idx(self.size.cols()))
        }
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
        let mut data: Vec<T> = Vec::with_capacity(self.data.as_ref().len());
        for d in self.data {
            data.push(f(d));
        }
        Grid2 {
            data,
            size: self.size,
            _marker: PhantomData,
        }
    }
}

impl<C, S, D> Index<Pos> for Grid2<C, S, D>
where
    S: AsRef<[C]>,
    D: GridSize,
{
    type Output = C;

    #[inline]
    fn index(&self, index: Pos) -> &Self::Output {
        &self.data.as_ref()[index.to_idx(self.size.cols())]
    }
}

impl<C, S, D> IndexMut<Pos> for Grid2<C, S, D>
where
    S: AsRef<[C]> + AsMut<[C]>,
    D: GridSize,
{
    #[inline]
    fn index_mut(&mut self, index: Pos) -> &mut Self::Output {
        &mut self.data.as_mut()[index.to_idx(self.size.cols())]
    }
}

impl<C, S, D> Index<usize> for Grid2<C, S, D>
where
    S: AsRef<[C]>,
{
    type Output = C;

    #[inline]
    fn index(&self, idx: usize) -> &Self::Output {
        &self.data.as_ref()[idx]
    }
}

impl<C, S, D> IndexMut<usize> for Grid2<C, S, D>
where
    S: AsRef<[C]> + AsMut<[C]>,
{
    #[inline]
    fn index_mut(&mut self, idx: usize) -> &mut Self::Output {
        &mut self.data.as_mut()[idx]
    }
}

impl<T, S, D> Grid2<T, S, D>
where
    T: std::fmt::Display,
    S: AsRef<[T]>,
    D: GridSize,
{
    pub fn print_display(&self) {
        let slice = self.data.as_ref();
        let cols = self.size.cols();
        let rows = self.size.rows();
        println!();
        for r in 0..rows {
            for c in 0..cols {
                print!("{}", slice[r * cols + c]);
            }
            println!();
        }
    }
}

impl<T, S, D> AsRef<[T]> for Grid2<T, S, D>
where
    S: AsRef<[T]>,
{
    #[inline]
    fn as_ref(&self) -> &[T] {
        self.data.as_ref()
    }
}

impl<T, S, D> AsMut<[T]> for Grid2<T, S, D>
where
    S: AsMut<[T]>,
{
    #[inline]
    fn as_mut(&mut self) -> &mut [T] {
        self.data.as_mut()
    }
}

pub struct Grid2Iterator<'g, T> {
    iter: core::slice::Iter<'g, T>,
    cols: isize,
    x: isize,
    y: isize,
}

impl<'g, T> Iterator for Grid2Iterator<'g, T> {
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

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'g, T> ExactSizeIterator for Grid2Iterator<'g, T> {}
impl<'g, T> ::core::iter::FusedIterator for Grid2Iterator<'g, T> {}

pub struct Grid2MutIterator<'g, T> {
    iter: core::slice::IterMut<'g, T>,
    cols: isize,
    x: isize,
    y: isize,
}

impl<'g, T> Iterator for Grid2MutIterator<'g, T> {
    type Item = (Pos, &'g mut T);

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

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'g, T> ExactSizeIterator for Grid2MutIterator<'g, T> {}
impl<'g, T> ::core::iter::FusedIterator for Grid2MutIterator<'g, T> {}

/// 2D grid padded with a 1-cell border ring of a sentinel value on all 4 sides.
///
/// Interior coordinates `(0..cols, 0..rows)` live at `(y + 1) * stride + (x + 1)`
/// where `stride = cols + 2`, so stepping 1 cell in any direction from an interior
/// index is always in-bounds without bounds checks.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct PaddedGrid2<C, S = Vec<C>, D = DynSize> {
    inner: Grid2<C, S, D>,
}

/// 1-cell-padded 2D grid with compile-time padded dimensions `STRIDE x PADDED_ROWS`.
pub type FixedPaddedGrid2<C, const STRIDE: usize, const PADDED_ROWS: usize, S = Vec<C>> =
    PaddedGrid2<C, S, FixedSize<STRIDE, PADDED_ROWS>>;

impl<C, S, D> PaddedGrid2<C, S, D>
where
    S: AsRef<[C]>,
    D: GridSize,
{
    #[inline]
    pub fn from_inner(inner: Grid2<C, S, D>) -> Self {
        assert!(inner.cols() >= 2 && inner.rows() >= 2);
        Self { inner }
    }

    #[inline]
    pub fn inner(&self) -> &Grid2<C, S, D> {
        &self.inner
    }

    #[inline]
    pub fn stride(&self) -> usize {
        self.inner.cols()
    }

    #[inline]
    pub fn cols(&self) -> usize {
        self.inner.cols() - 2
    }

    #[inline]
    pub fn rows(&self) -> usize {
        self.inner.rows() - 2
    }

    #[inline]
    pub fn pos_to_idx(&self, pos: Pos) -> usize {
        ((pos.1 + 1) as usize) * self.inner.cols() + (pos.0 + 1) as usize
    }

    #[inline]
    pub fn idx_to_pos(&self, idx: usize) -> Pos {
        let s = self.inner.cols();
        Pos::from(((idx % s) as isize - 1, (idx / s) as isize - 1))
    }

    /// Steps 1 cell from an interior flat index. Always in-bounds for any interior cell.
    #[inline]
    pub fn step_idx(&self, idx: usize, dir: Direction) -> usize {
        self.inner.step_idx(idx, dir)
    }

    /// # Safety
    /// `idx` must be within bounds of the padded storage.
    #[inline]
    pub unsafe fn get_unchecked(&self, idx: usize) -> &C {
        unsafe { self.inner.get_unchecked(idx) }
    }

    #[inline]
    pub fn as_slice(&self) -> &[C] {
        self.inner.as_slice()
    }

    /// Iterates over interior cells `(flat_idx, interior_pos, &cell)`, skipping the 1-cell border.
    #[inline]
    pub fn iter_interior(&self) -> impl Iterator<Item = (usize, Pos, &C)> {
        let stride = self.inner.cols();
        let cols = self.cols();
        let rows = self.rows();
        let slice = self.inner.as_slice();
        (0..rows).flat_map(move |y| {
            let row_start = (y + 1) * stride + 1;
            slice[row_start..row_start + cols]
                .iter()
                .enumerate()
                .map(move |(x, cell)| (row_start + x, Pos::from((x as isize, y as isize)), cell))
        })
    }
}

impl<C, S, D> PaddedGrid2<C, S, D>
where
    S: AsRef<[C]> + AsMut<[C]>,
    D: GridSize,
{
    #[inline]
    pub fn inner_mut(&mut self) -> &mut Grid2<C, S, D> {
        &mut self.inner
    }

    /// # Safety
    /// `idx` must be within bounds of the padded storage.
    #[inline]
    pub unsafe fn get_unchecked_mut(&mut self, idx: usize) -> &mut C {
        unsafe { self.inner.get_unchecked_mut(idx) }
    }

    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [C] {
        self.inner.as_mut_slice()
    }
}

impl<C: Clone> PaddedGrid2<C, Vec<C>, DynSize> {
    /// Parses a rectangular string grid into a 1-cell-padded grid filled with `pad` around the border.
    pub fn from_str_padded<F>(s: &str, pad: C, mut p: F) -> Self
    where
        F: FnMut(u8) -> C,
    {
        let mut lines = s.lines();
        let Some(first) = lines.next() else {
            return Self {
                inner: Grid2::from_raw(vec![pad; 4], 2, 2),
            };
        };

        let cols = first.len();
        let stride = cols + 2;
        let est_rows = (s.len() + 1) / (cols + 1);
        let mut data = Vec::with_capacity(stride * (est_rows.max(1) + 2));

        data.resize(stride, pad.clone());

        data.push(pad.clone());
        data.extend(first.bytes().map(&mut p));
        data.push(pad.clone());
        let mut rows = 1;

        for line in lines {
            debug_assert_eq!(line.len(), cols);
            data.push(pad.clone());
            data.extend(line.bytes().map(&mut p));
            data.push(pad.clone());
            rows += 1;
        }

        data.resize(data.len() + stride, pad);

        Self {
            inner: Grid2::from_raw(data, stride, rows + 2),
        }
    }

    pub fn new_fill_with<F>(mut f: F, pad: C, cols: usize, rows: usize) -> Self
    where
        F: FnMut() -> C,
    {
        let stride = cols + 2;
        let mut data = Vec::with_capacity(stride * (rows + 2));
        data.resize(stride, pad.clone());
        for _ in 0..rows {
            data.push(pad.clone());
            for _ in 0..cols {
                data.push(f());
            }
            data.push(pad.clone());
        }
        data.resize(data.len() + stride, pad);
        Self {
            inner: Grid2::from_raw(data, stride, rows + 2),
        }
    }
}

impl<C, S, D> Index<usize> for PaddedGrid2<C, S, D>
where
    S: AsRef<[C]>,
    D: GridSize,
{
    type Output = C;

    #[inline]
    fn index(&self, idx: usize) -> &Self::Output {
        &self.inner.as_slice()[idx]
    }
}

impl<C, S, D> IndexMut<usize> for PaddedGrid2<C, S, D>
where
    S: AsRef<[C]> + AsMut<[C]>,
    D: GridSize,
{
    #[inline]
    fn index_mut(&mut self, idx: usize) -> &mut Self::Output {
        &mut self.inner.as_mut_slice()[idx]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iter() {
        let grid = Grid2::from_raw(vec![1, 2, 3, 4], 2, 2);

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
        let grid = Grid2::from_raw(vec![1, 2, 3, 4], 2, 2);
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

    #[test]
    fn grid2_array_storage() {
        let mut grid = Grid2::from_array([1, 2, 3, 4], 2, 2);
        assert_eq!(grid.get_cell(Pos::from((1, 0))), Some(&2));
        assert_eq!(grid.get_cell(Pos::from((-1, 0))), None);
        grid[Pos::from((0, 1))] = 9;
        assert_eq!(grid.as_slice(), &[1, 2, 9, 4]);
    }

    #[test]
    fn padded_grid_basics() {
        let g = PaddedGrid2::from_str_padded("ab\ncd\n", b'#', |b| b);
        assert_eq!((g.cols(), g.rows(), g.stride()), (2, 2, 4));
        let i00 = g.pos_to_idx(Pos::from((0, 0)));
        assert_eq!(g[i00], b'a');
        assert_eq!(g[g.step_idx(i00, Direction::Up)], b'#');
        assert_eq!(g[g.step_idx(i00, Direction::Left)], b'#');
        assert_eq!(g[g.step_idx(i00, Direction::Right)], b'b');
        assert_eq!(g[g.step_idx(i00, Direction::Down)], b'c');

        let interior: Vec<_> = g.iter_interior().map(|(_, p, &c)| (p, c)).collect();
        assert_eq!(
            interior,
            vec![
                (Pos::from((0, 0)), b'a'),
                (Pos::from((1, 0)), b'b'),
                (Pos::from((0, 1)), b'c'),
                (Pos::from((1, 1)), b'd'),
            ]
        );
    }

    #[test]
    fn fixed_grid_basics() {
        let g = FixedGrid2::<u8, 2, 2, _>::from_fixed_array([10, 20, 30, 40]);
        assert_eq!(g.get_cell(Pos::from((1, 1))), Some(&40));
        assert_eq!(g.get_cell(Pos::from((2, 0))), None);
        assert_eq!(g.step_idx(0, Direction::Down), 2);

        let padded = FixedPaddedGrid2::<u8, 4, 4>::from_inner(
            FixedGrid2::<u8, 4, 4>::from_str_fixed_padded("ab\ncd", b'#', |b| b),
        );
        let i00 = padded.pos_to_idx(Pos::from((0, 0)));
        assert_eq!(padded[i00], b'a');
        assert_eq!(padded[padded.step_idx(i00, Direction::Up)], b'#');
    }
}

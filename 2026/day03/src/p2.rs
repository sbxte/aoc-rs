type Coord = i16;
type V2 = (Coord, Coord);
type Index = u16;

#[derive(Clone)]
pub struct Parsed {
    grid: Vec<bool>,
    /// Another grid, row major,
    /// accessed by array[Y * cols + X]
    /// Number of trees with positions less than X for row Y
    cnt_ltx: Vec<Index>,
    positions: Vec<V2>,
    rxs: Vec<Index>,
    cols: Index,
    rows: Index,
}

pub fn parse(input: &str) -> Parsed {
    let input = input.trim();

    let cols = input
        .as_bytes()
        .split(|b| *b == b'\n')
        .next()
        .unwrap()
        .len();
    let rows = input.as_bytes().split(|b| *b == b'\n').count();

    let mut grid = Vec::with_capacity(cols * rows);
    let mut cnt_ltx = Vec::with_capacity((cols + 1) * rows);
    let mut positions = vec![];
    let mut rxs = Vec::with_capacity(rows + 1);
    let mut idx = 0;
    for (r, line) in input.as_bytes().split(|b| *b == b'\n').enumerate() {
        let mut c_ltx = 0;
        rxs.push(idx);
        for (c, chr) in line.iter().enumerate() {
            let is_tree = *chr == b'#';

            grid.push(is_tree);
            cnt_ltx.push(c_ltx);

            if is_tree {
                positions.push((c as Coord, r as Coord));
                c_ltx += 1;
                idx += 1;
            }
        }
        cnt_ltx.push(c_ltx);
    }
    rxs.push(idx);

    Parsed {
        grid,
        positions,
        rxs,
        cnt_ltx,
        cols: cols as Index,
        rows: rows as Index,
    }
}

#[inline]
fn v2i_us(v: (usize, usize), cols: usize) -> usize {
    (v.1) * (cols) + (v.0)
}

pub fn logic(p: Parsed) -> u32 {
    let Parsed {
        grid,
        positions,
        rxs,
        cols,
        rows,
        cnt_ltx,
    } = p;

    let mut squares: u32 = 0;
    let len = positions.len();
    for i in 0..len {
        let v0 = unsafe { positions.get_unchecked(i) };

        // Alright let me explain the algebra here
        // originally this was
        //
        // v0 = (x0, y0)
        // v1 = (x1, y1)
        // delta = (dx, dy) = (x1 - x0, y1 - y0)
        // delta90 = (-dy, dx)
        //
        // the other corners to check are at
        // vc = v0 + delta90
        // vd = v1 + delta90
        //
        // expanding the algebra we get
        // vc = (x0 - dy, y0 + dx)
        // = (x0 - y1 + y0, y0 + x1 - x0)
        // = (x0 + y0 - y1, y0 - x0 + x1)
        // = (xc, yc)
        //
        // vd = (x1 - dy, y1 + dx)
        // = (x1 - y1 + y0, y1 + x1 - x0)
        // = (y0 + x1 - y0, -x0 + x1 + y1)
        // = (xd, yd)
        //
        // their indices inside the grid would then be
        // idx_c = yc * cols + xc
        // = (y0 - x0 + x1) * cols + (x0 + y0 - y1)
        //
        // idx_d = yd * cols + xd
        // = (-x0 + x1 + y1) * cols + (y0 + x1 - y1)
        //
        // now considering that we have, 3 loops,
        // we can cache some computation based on what each loop gives
        // preloop: cols
        // loop 1: x0 and y0
        // loop 2: y1
        // loop 3: x1
        //
        // so the indices can be expressed in those layers
        // idx_c = (y0 - x0) * cols + x1 * cols + (x0 + y0) - y1
        // = ((y0 - x0) * cols + (x0 + y0)) + (x1 * cols) - y1
        //
        // idx_d = (-x0 * cols) + (x1 * cols) + (y1 * cols) + y0 + x1 - y1
        // idx_d = (-x0 * cols + y0) + (x1 * cols + x1) + (y1 * cols - y1)
        //
        // and such can be factored as
        //
        // m = x1 * cols
        // base_c = ((y0 - x0) * cols + (x0 + y0))
        // base_d = (-x0 * cols + y0)
        //
        // ybase_c = base_c - y1
        // ybase_d = base_d + (y1 * cols - y1)
        //
        // idx_c = ybase_c + m
        // idx_d = ybase_d + m + x1
        //
        // these indices are guaranteed to be non negative,
        // so we have no worries about casting

        let ccols = cols as Coord;
        let base_c = (v0.1 - v0.0) * ccols + (v0.0 + v0.1);
        let base_d = (-v0.0) * ccols + v0.1;

        for y in (v0.1 as usize)..(rows as usize).min((v0.1 + v0.0 + 1) as usize) {
            let lo = unsafe { rxs.get_unchecked(y) };
            let i_lb = lo
                + unsafe {
                    cnt_ltx
                        .get_unchecked(v2i_us((v0.0 as usize + 1, y as usize), cols as usize + 1))
                };
            let i_rb = lo
                + unsafe {
                    cnt_ltx.get_unchecked(v2i_us(
                        (
                            (cols as usize).min(v0.0 as usize + rows as usize - y),
                            y as usize,
                        ),
                        cols as usize + 1,
                    ))
                };

            let ycoord = y as Coord;
            let ybase_c = base_c - ycoord;
            let ybase_d = base_d + ycoord * (ccols - 1);

            for ii in i_lb..i_rb {
                let x1 = unsafe { positions.get_unchecked(ii as usize).0 };
                let m = x1 * ccols;
                let idx_c = ybase_c + m;
                let idx_d = ybase_d + m + x1;

                unsafe {
                    if *grid.get_unchecked(idx_c as usize) & *grid.get_unchecked(idx_d as usize) {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

pub fn part2(input: &str) -> u32 {
    logic(parse(input))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample1() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part2(input), 5);
    }

    #[test]
    fn sample2() {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part2(input), 196);
    }
}

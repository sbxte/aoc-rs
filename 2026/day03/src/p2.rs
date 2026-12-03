fn parse(input: &str) -> (Vec<bool>, Vec<(isize, isize)>, usize, usize) {
    let cols = input.lines().next().unwrap().trim().len();
    let rows = input.lines().count();

    let mut grid = Vec::with_capacity(cols * rows);
    let mut positions = vec![];
    for (r, line) in input.lines().enumerate() {
        let line = line.trim();
        for (c, chr) in line.chars().enumerate() {
            positions.push((r as isize, c as isize));
            grid.push(chr == '#');
        }
    }

    (grid, positions, rows, cols)
}

fn v2i(v: (isize, isize), cols: usize) -> usize {
    (v.1 as usize) * cols + (v.0 as usize)
}

fn addv(v1: (isize, isize), v2: (isize, isize)) -> (isize, isize) {
    (v1.0 + v2.0, v1.1 + v2.1)
}

// out of bounds
fn oob(v: (isize, isize), rows: usize, cols: usize) -> bool {
    if v.0 < 0 || v.1 < 0 {
        return true;
    }
    (v.0 as usize) >= cols || (v.1 as usize) >= rows
}

pub fn part2(input: &str) -> u32 {
    let (grid, positions, rows, cols) = parse(input);

    let mut squares = 0;
    for i in 0..positions.len() {
        for ii in (i + 1)..positions.len() {
            let v0 = positions[i];
            let v1 = positions[ii];
            let delta = (v1.0 - v0.0, v1.1 - v0.1);
            let delta90 = (-delta.1, delta.0);

            let va = v0;
            let vb = v1;
            let vc = addv(v0, delta90);
            let vd = addv(v1, delta90);
            if oob(va, rows, cols)
                || oob(vb, rows, cols)
                || oob(vc, rows, cols)
                || oob(vd, rows, cols)
            {
                continue;
            }

            if grid[v2i(va, cols)]
                && grid[v2i(vb, cols)]
                && grid[v2i(vc, cols)]
                && grid[v2i(vd, cols)]
            {
                squares += 1;
            }
        }
    }

    squares / 2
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

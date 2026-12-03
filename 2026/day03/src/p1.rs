fn parse(input: &str) -> (Vec<bool>, usize, usize) {
    let cols = input.lines().next().unwrap().trim().len();
    let rows = input.lines().count();

    let mut grid = Vec::with_capacity(cols * rows);
    for line in input.lines() {
        let line = line.trim();
        for c in line.chars() {
            grid.push(c == '#');
        }
    }

    (grid, rows, cols)
}

fn rc2i(row: usize, col: usize, cols: usize) -> usize {
    row * cols + col
}

pub fn part1(input: &str) -> u32 {
    let (grid, rows, cols) = parse(input);

    let mut squares = 0;
    for r in 0..rows {
        for c in 0..cols {
            if !grid[rc2i(r, c, cols)] {
                continue;
            }

            for c1 in (c + 1)..cols {
                let d = c1 - c;
                if r + d >= rows {
                    break;
                }

                if grid[rc2i(r, c1, cols)]
                    && grid[rc2i(r + d, c, cols)]
                    && grid[rc2i(r + d, c1, cols)]
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample() {
        let input = "#####
#####
#####
#####
#####";
        assert_eq!(part1(input), 30);
    }
}

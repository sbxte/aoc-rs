// Acquired from max string length from input
const MIN_MOD: u8 = 1;
const MAX_MOD: u8 = 8;

fn solve_line(line: &[u8]) -> u8 {
    'mod_iter: for m in MIN_MOD..=MAX_MOD {
        // note: can use bitshift to compress
        // into variable of size one byte
        let mut mod_map = [0; MAX_MOD as usize];
        for (idx, chr) in line.iter().enumerate() {
            let chr = *chr;
            if chr == b'?' {
                continue;
            }

            let entry = unsafe { *mod_map.get_unchecked(idx % m as usize) };
            if entry == 0 || entry == chr {
                unsafe { *mod_map.get_unchecked_mut(idx % m as usize) = chr };
            } else {
                continue 'mod_iter;
            }
        }
        // no errors found, use this mod
        return m;
    }

    // yea yea
    return MAX_MOD;
}

pub fn part1(input: &str) -> u32 {
    let mut total = 0;
    for line in input.trim().as_bytes().split(|b| *b == b'\n') {
        let min = solve_line(line);
        total += min as u32;
    }
    total
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(part1(input), 16);
    }
}

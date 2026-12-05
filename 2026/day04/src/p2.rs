// Acquired from data preprocessing
// Number seems super round, I think this is intentionally set by the author
const FULL_TAPE_LEN: usize = 20_000;

// Assumes every single character appears in the input
const MIN_MOD: usize = 6;
const MAX_MOD: usize = FULL_TAPE_LEN;

type POS = u16;

struct Preparation {
    positions: Vec<POS>,
    colors: Vec<u8>,
}

fn prepare(input: &str) -> Preparation {
    let mut positions = vec![];
    let mut colors = vec![];
    for (p, c) in input
        .as_bytes()
        .iter()
        .filter(|&&b| b != b'\n')
        .enumerate()
        .filter(|(_, b)| **b != b'?')
        .map(|(i, &b)| (i as u16, b))
    {
        positions.push(p);
        colors.push(c);
    }

    Preparation { positions, colors }
}

pub fn part2_naive_mod_base_walk(input: &str) -> u32 {
    let iter = input.as_bytes().iter().filter(|b| **b != b'\n');

    'mod_iter: for m in MIN_MOD..MAX_MOD {
        let mut mod_map = [0; MAX_MOD];

        for (idx, chr) in iter.clone().map(|&c| c).enumerate() {
            if chr == b'?' {
                continue;
            }
            let entry = unsafe { *mod_map.get_unchecked(idx % m) };
            if entry == 0 || entry == chr {
                unsafe {
                    *mod_map.get_unchecked_mut(idx % m) = chr;
                }
            } else {
                continue 'mod_iter;
            }
        }

        return m as u32;
    }

    unreachable!("Sol not found")
}

pub fn part2_pair_base_invalidation(input: &str) -> u32 {
    let Preparation { positions, colors } = prepare(input);

    // Filter for invalid pairs and cross it out from our sieve
    let mut bad_distances = [false; FULL_TAPE_LEN];

    for dist in positions
        .iter()
        .enumerate()
        .take(10)
        .map(|(i, p)| (i, *p, unsafe { *colors.get_unchecked(i) }))
        .flat_map(|(i1, p1, c1)| {
            positions
                .iter()
                .enumerate()
                .skip(i1 + 1)
                .take(positions.len() / 2)
                .map(|(i2, p2)| (*p2, unsafe { *colors.get_unchecked(i2) }))
                .filter(move |(_, c2)| c1 != *c2)
                .map(move |(p2, _)| p2 - p1)
        })
    {
        unsafe {
            *bad_distances.get_unchecked_mut(dist as usize) = true;
        }
    }

    'mod_iter: for m in (MIN_MOD..MAX_MOD).filter(|m| unsafe { !*bad_distances.get_unchecked(*m) })
    {
        let mut mod_map = [0; MAX_MOD];

        for (pos, col) in positions
            .iter()
            .enumerate()
            .map(|(i, p)| (*p, unsafe { *colors.get_unchecked(i) }))
        {
            let pos = pos as usize;
            let entry = unsafe { *mod_map.get_unchecked(pos % m) };
            if entry == 0 || entry == col {
                unsafe {
                    *mod_map.get_unchecked_mut(pos % m) = col;
                }
            } else {
                continue 'mod_iter;
            }
        }

        return m as u32;
    }

    unreachable!("Sol not found")
}

#[inline]
pub fn part2(input: &str) -> u32 {
    // part2_naive_mod_base_walk(input)
    part2_pair_base_invalidation(input)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(part2(input), 16);
    }
}

// Acquired from data preprocessing
// Number seems super round, I think this is intentionally set by the author
const FULL_TAPE_LEN: usize = 20_000;

// Assumes every single character appears in the input
const MIN_MOD: usize = 6;
const MAX_MOD: usize = FULL_TAPE_LEN;

type POS = u16;

struct Preparation {
    full_tape: Vec<u8>,
    positions: Vec<POS>,
}

fn prepare(input: &str) -> Preparation {
    let mut full_tape = Vec::with_capacity(input.len());
    full_tape.extend(input.as_bytes().iter().filter(|&&b| b != b'\n'));

    let mut positions = vec![];
    for idx in full_tape
        .iter()
        .enumerate()
        .filter(|(_, b)| **b != b'?')
        .map(|(i, _)| i)
    {
        positions.push(idx as POS);
    }

    Preparation {
        full_tape,
        positions,
    }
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
    let Preparation {
        full_tape,
        positions,
    } = prepare(input);

    // Filter for invalid pairs and cross it out from our sieve
    let mut bad_distances = [false; FULL_TAPE_LEN];

    for (i1, &p1) in positions.iter().enumerate().take(4) {
        for &p2 in positions[(i1 + 1)..positions.len()].iter() {
            unsafe {
                let dist = p2 - p1;
                if full_tape.get_unchecked(p1 as usize) != full_tape.get_unchecked(p2 as usize) {
                    *bad_distances.get_unchecked_mut(dist as usize) = true;
                }
            }
        }
    }

    'mod_iter: for m in MIN_MOD..MAX_MOD {
        let mut mod_map = [0; MAX_MOD];

        for (idx, chr) in positions
            .iter()
            .filter(|&&p| unsafe { !*bad_distances.get_unchecked(p as usize) })
            .map(|&p| (p, unsafe { *full_tape.get_unchecked(p as usize) }))
        {
            let idx = idx as usize;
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

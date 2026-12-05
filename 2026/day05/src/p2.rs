use super::*;

pub fn part2(input: &str) -> u32 {
    let buttons: Vec<_> = input
        .trim()
        .as_bytes()
        .split(|b| *b == b' ')
        .map(|b| parse_btn(b))
        .collect();

    let mut numbers = [false; 10_000];
    // A node is marked as seen the moment it is discovered, so each of the
    // 10_000 possible values is queued at most once. The extra slot lets the
    // branchless push below always write at index `next_len`.
    let mut fresh_nums = vec![0u16; 10_001];
    let mut next_nums = vec![0u16; 10_001];

    // fresh_nums[0] is already 0
    let mut fresh_len = 1usize;
    numbers[0] = true;

    let mut sum = 0u32;

    while fresh_len > 0 {
        let mut next_len = 0usize;

        for b in &buttons {
            for &n in &fresh_nums[..fresh_len] {
                let nn = apply_btn(b, n as u32);

                // Branchless push: always write, only advance if it was new.
                unsafe {
                    let seen = numbers.get_unchecked_mut(nn as usize);
                    let is_new = !*seen;
                    *seen = true;
                    *next_nums.get_unchecked_mut(next_len) = nn as u16;
                    next_len += is_new as usize;
                    sum += nn * is_new as u32;
                }
            }
        }

        core::mem::swap(&mut fresh_nums, &mut next_nums);
        fresh_len = next_len;
    }

    sum
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part2(input), 35332647);
    }
}

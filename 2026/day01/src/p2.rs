// Apparently with the first part running before this,
// the cpu cache is hot and primed
//
// resulting in this, or rather whichever function to run second
// to run in sub 10μs speeds

pub fn part2(input: &str) -> u32 {
    let mut counts = [0u8; 1000];
    for line in input.as_bytes().chunks_exact(4) {
        unsafe {
            let x = (line.get_unchecked(0) - b'0') as usize * 100
                + (line.get_unchecked(1) - b'0') as usize * 10
                + (line.get_unchecked(2) - b'0') as usize;
            let c = counts.get_unchecked_mut(x);
            *c = c.unchecked_add(1);
        }
    }

    let mut firstc = u8::MAX;
    let mut firstx = usize::MAX;
    let mut secondc = u8::MAX;
    let mut secondx = usize::MAX;
    let mut thirdc = u8::MAX;
    let mut thirdx = usize::MAX;
    for (x, c) in counts.into_iter().enumerate() {
        if c == 0 {
            continue;
        }

        if c <= firstc {
            thirdx = secondx;
            thirdc = secondc;

            secondx = firstx;
            secondc = firstc;

            firstx = x;
            firstc = c;
        } else if c <= secondc {
            thirdx = secondx;
            thirdc = secondc;

            secondx = x;
            secondc = c;
        } else if c <= thirdc {
            thirdx = x;
            thirdc = c;
        }
    }

    (firstx as u32) * (secondx as u32) * (thirdx as u32)
}

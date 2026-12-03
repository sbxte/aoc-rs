// Hashmap based: avg 80μs
// Static array based map: avg 20μs
// With unchecked get, avg 12μs

pub fn part1(input: &str) -> u32 {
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

    let mut firstc = 0;
    let mut firstx = 0;
    let mut secondc = 0;
    let mut secondx = 0;
    let mut thirdc = 0;
    let mut thirdx = 0;
    for (x, c) in counts.into_iter().enumerate() {
        if c >= firstc {
            thirdx = secondx;
            thirdc = secondc;

            secondx = firstx;
            secondc = firstc;

            firstx = x;
            firstc = c;
        } else if c >= secondc {
            thirdx = secondx;
            thirdc = secondc;

            secondx = x;
            secondc = c;
        } else if c >= thirdc {
            thirdx = x;
            thirdc = c;
        }
    }

    (firstx as u32) * (secondx as u32) * (thirdx as u32)
}

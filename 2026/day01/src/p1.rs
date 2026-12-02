// Hashmap based: avg 80μs
// Static array based map: avg 20μs

pub fn part1(input: &str) -> u32 {
    let mut counts = [0; 1000];
    for line in input.lines() {
        let x = line.parse::<u32>().unwrap();
        counts[x as usize] += 1;
    }

    let mut firstc = 0;
    let mut firstx = 0;
    let mut secondc = 0;
    let mut secondx = 0;
    let mut thirdc = 0;
    let mut thirdx = 0;
    for (x, c) in counts.into_iter().enumerate() {
        let x = x as u32;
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

    firstx * secondx * thirdx
}

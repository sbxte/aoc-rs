pub fn part2(input: &str) -> u32 {
    let mut counts = [u32::MAX; 1000];
    for line in input.lines() {
        let x = line.parse::<u32>().unwrap();
        counts[x as usize] += 1;
    }

    let mut firstc = u32::MAX;
    let mut firstx = u32::MAX;
    let mut secondc = u32::MAX;
    let mut secondx = u32::MAX;
    let mut thirdc = u32::MAX;
    let mut thirdx = u32::MAX;
    for (x, c) in counts.into_iter().enumerate() {
        let x = x as u32;
        if c == u32::MAX {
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

    firstx * secondx * thirdx
}

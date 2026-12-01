use std::collections::HashMap;

pub fn part1(input: &str) -> u32 {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let x = line.parse::<u32>().unwrap();
        if counts.contains_key(&x) {
            *counts.get_mut(&x).unwrap() += 1;
        } else {
            counts.insert(x, 1);
        }
    }

    let mut firstc = 0;
    let mut firstx = 0;
    let mut secondc = 0;
    let mut secondx = 0;
    let mut thirdc = 0;
    let mut thirdx = 0;
    for (x, c) in counts {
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

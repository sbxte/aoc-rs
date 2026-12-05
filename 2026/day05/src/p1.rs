use std::collections::HashSet;

use super::*;

pub fn part1(input: &str) -> u32 {
    let mut buttons: Vec<_> = input
        .trim()
        .as_bytes()
        .split(|b| *b == b' ')
        .map(|b| parse_btn(b))
        .collect();

    buttons.push(Button::End);

    let mut results = HashSet::new();

    let iter = buttons.iter();

    for seq in iter.clone().flat_map({
        let iteri = iter.clone();
        move |e1| {
            iteri.clone().flat_map({
                let iterii = iter.clone();
                move |e2| iterii.clone().map(move |e3| [e1, e2, e3])
            })
        }
    }) {
        let res = seq
            .iter()
            .take_while(|&b| !is_end(b))
            .fold(0, |acc, x| apply_btn(x, acc));
        results.insert(res);
    }

    results.iter().sum()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn sample() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(input), 4268);
    }
}

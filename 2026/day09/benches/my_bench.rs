use std::hint::black_box;

use aoc2026d09l::p1::*;
use aoc2026d09l::p2::*;
use aoc2026d09l::solve_cfg;
use criterion::{Criterion, criterion_group, criterion_main};

pub fn bench_p1(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 1", |b| b.iter(|| black_box(part1(input))));
    // c.bench_function("part 1 (no LUT)", |b| {
    //     b.iter(|| black_box(solve_cfg::<false, false>(input)))
    // });
}

pub fn bench_p2(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 2", |b| b.iter(|| black_box(part2(input))));
    // c.bench_function("part 2 (no LUT)", |b| {
    //     b.iter(|| black_box(solve_cfg::<true, false>(input)))
    // });
}

criterion_group!(benches, bench_p1, bench_p2);
criterion_main!(benches);

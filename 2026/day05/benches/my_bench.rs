use std::hint::black_box;

use aoc2026d05l::p1::*;
use aoc2026d05l::p2;
use criterion::{Criterion, criterion_group, criterion_main};

pub fn bench_p1(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 1", |b| b.iter(|| black_box(part1(input))));
}

pub fn bench_p2(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 2 whole", |b| b.iter(|| black_box(p2::part2(input))));
    c.bench_function("part 2 parse", |b| b.iter(|| black_box(p2::parse(input))));
}

criterion_group!(benches, bench_p1, bench_p2);
criterion_main!(benches);

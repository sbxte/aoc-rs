use std::hint::black_box;

use aoc2026d04l::p1::*;
use aoc2026d04l::p2::*;
use criterion::{Criterion, criterion_group, criterion_main};

pub fn bench_p1(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 1", |b| b.iter(|| black_box(part1(input))));
}

pub fn bench_p2(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 2 naive", |b| {
        b.iter(|| black_box(part2_naive_mod_base_walk(input)))
    });
    c.bench_function("part 2 base pair invalidation", |b| {
        b.iter(|| black_box(part2_pair_base_invalidation(input)))
    });
}

criterion_group!(benches, bench_p1, bench_p2);
criterion_main!(benches);

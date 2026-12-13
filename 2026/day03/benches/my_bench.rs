use std::hint::black_box;

use aoc2026d03l::p1::*;
use aoc2026d03l::p2::*;
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};

pub fn bench_p1(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 1", |b| b.iter(|| black_box(part1(input))));
}

pub fn bench_p2(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 2 whole", |b| b.iter(|| black_box(part2(input))));
    c.bench_function("part 2 parse", |b| b.iter(|| black_box(parse(input))));
    c.bench_function("part 2 logic", |b| {
        b.iter_batched(
            || parse(input),
            |s| black_box(logic(s)),
            BatchSize::LargeInput,
        )
    });
}

criterion_group!(benches, bench_p1, bench_p2);
criterion_main!(benches);

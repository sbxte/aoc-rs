use std::hint::black_box;

use aoc2026d03l::p2::*;
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};

pub fn bench_whole(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 2", |b| b.iter(|| black_box(part2(input))));
}

pub fn bench_parse(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 2 parse", |b| b.iter(|| black_box(parse(input))));
}

pub fn bench_logic(c: &mut Criterion) {
    let input = include_str!("../src/input.txt");
    c.bench_function("part 2 logic", |b| {
        b.iter_batched(
            || parse(input),
            |s| black_box(logic(s)),
            BatchSize::LargeInput,
        )
    });
}

criterion_group!(benches, bench_whole, bench_parse, bench_logic);
criterion_main!(benches);

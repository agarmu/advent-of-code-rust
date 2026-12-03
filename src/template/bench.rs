use std::fs;
use std::hint::black_box;

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Throughput};

pub use criterion::Criterion;

use crate::template::runner::ParseResult;
use crate::template::{Day, get_data_path};

pub fn read_input(year: u16, day: Day) -> Option<String> {
    fs::read_to_string(get_data_path(year, "inputs", day, ".txt")).ok()
}

pub fn group(
    c: &mut Criterion,
    year: u16,
    day: Day,
    input_len: usize,
) -> BenchmarkGroup<'_, WallTime> {
    let mut group = c.benchmark_group(format!("{year}-{day}"));
    group.throughput(Throughput::Bytes(input_len as u64));
    group
}

pub fn bench_parse<I: Copy, P: ParseResult>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    func: fn(I) -> P,
    input: I,
) -> Option<P::Output> {
    let parsed = func(input).into_parsed().ok()?;
    let func = black_box(func);
    group.bench_function("parse", |b| b.iter(|| func(black_box(input))));
    Some(parsed)
}

pub fn bench_part<I: Copy, T>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    part: u8,
    func: fn(I) -> T,
    input: I,
) {
    let func = black_box(func);
    group.bench_function(format!("part_{part}"), |b| {
        b.iter(|| func(black_box(input)))
    });
}

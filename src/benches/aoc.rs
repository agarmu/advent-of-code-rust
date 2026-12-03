// `harness = false` benches are built with `cfg(test)` but without the test harness, so each
// solution's `mod tests` compiles with its `#[test]` fns stripped, leaving its imports unused.
#![allow(unused_imports, dead_code)]

use criterion::{Criterion, criterion_group, criterion_main};

include!(concat!(env!("OUT_DIR"), "/modules.rs"));
include!(concat!(env!("OUT_DIR"), "/benches.rs"));

fn solutions(c: &mut Criterion) {
    for bench in BENCHES {
        bench(c);
    }
}

criterion_group!(benches, solutions);
criterion_main!(benches);

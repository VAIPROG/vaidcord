use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vaidcord_quality::formatter::snowflake_time_ms;

fn timestamp(c: &mut Criterion) {
    c.bench_function("snowflake_time_ms", |b| {
        b.iter(|| snowflake_time_ms(black_box(1499484508611936439)))
    });
}
criterion_group!(benches, timestamp);
criterion_main!(benches);

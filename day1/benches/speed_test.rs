use criterion::{Criterion, criterion_group, criterion_main};
use tokio::runtime::Runtime;

async fn load_fixtures() -> String {
    shared::read_input_string("day1").await
}

fn criterion_benchmark(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let input = rt.block_on(load_fixtures());

    let mut group = c.benchmark_group("AOC");
    group.sample_size(500);

    group.bench_function("WithHashSet", |b| {
        b.iter(|| {
            day::aoc_algo(false, std::hint::black_box(&input));
        })
    });
    group.bench_function("Iteration", |b| {
        b.iter(|| {
            day::aoc_algo_mk(false, std::hint::black_box(&input));
        })
    });
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);

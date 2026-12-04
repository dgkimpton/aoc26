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

    group.bench_function("WithHashSet Part 1", |b| {
        b.iter(|| {
            let result = day::aoc_algo(false, std::hint::black_box(&input));
            assert_eq!(261880080, std::hint::black_box(result));
        })
    });

    group.bench_function("Iteration Part1", |b| {
        b.iter(|| {
            let result = day::aoc_algo_mk(false, std::hint::black_box(&input));
            assert_eq!(261880080, std::hint::black_box(result));
        })
    });
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);

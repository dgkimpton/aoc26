use criterion::{Criterion, criterion_group, criterion_main};
use tokio::runtime::Runtime;

async fn load_fixtures() -> String {
    shared::read_input_string("day2").await
}

fn criterion_benchmark(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let input = rt.block_on(load_fixtures());

    let mut group = c.benchmark_group("AOC");

    group.bench_function("Day2 Part 1", |b| {
        b.iter(|| {
            let result = day2::aoc_algo(false, std::hint::black_box(&input));
            assert_eq!(3577, std::hint::black_box(result));
        })
    });

    group.bench_function("Day2 Part 2", |b| {
        b.iter(|| {
            let result = day2::aoc_algo(true, std::hint::black_box(&input));
            assert_eq!(5947, std::hint::black_box(result));
        })
    });

    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);

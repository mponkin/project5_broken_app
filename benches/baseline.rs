use broken_app::{algo, concurrency, sum_even};
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};

fn bench_sum_even(c: &mut Criterion) {
    let data: Vec<i64> = (0..50_000).collect();
    c.bench_function("sum_even", |b| b.iter(|| sum_even(&data)));
}

fn bench_fib(c: &mut Criterion) {
    c.bench_function("slow_fib", |b| b.iter(|| algo::slow_fib(32)));
}

fn bench_dedup(c: &mut Criterion) {
    let data: Vec<u64> = (0..5_000).flat_map(|n| [n, n]).collect();
    c.bench_function("slow_dedup", |b| {
        b.iter_batched(
            || data.clone(),
            |v| {
                let _ = algo::slow_dedup(&v);
            },
            BatchSize::SmallInput,
        )
    });
}

fn bench_race_increment(c: &mut Criterion) {
    let iterations = 100_000;
    let threads_count = 4;
    c.bench_function("race_increment", |b| {
        let _ = b.iter(|| concurrency::race_increment(iterations, threads_count));
    });
}

criterion_group!(
    benches,
    bench_sum_even,
    bench_fib,
    bench_dedup,
    bench_race_increment
);
criterion_main!(benches);

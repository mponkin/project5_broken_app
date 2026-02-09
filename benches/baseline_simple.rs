use broken_app::{algo, concurrency, sum_even};
use std::time::Instant;

fn time_it(label: &str, mut f: impl FnMut()) {
    let start = Instant::now();
    f();
    let elapsed = start.elapsed();
    println!("{label}: {:?}", elapsed);
}

fn main() {
    let data: Vec<i64> = (0..1_000_000).collect();
    let fib_n = 35;
    let dedup_data: Vec<u64> = (0..10_000).flat_map(|n| [n, n]).collect();
    let iterations = 100_000;
    let threads_count = 4;

    // Несколько прогонов для устойчивости.
    for _ in 0..5 {
        time_it("sum_even", || {
            let _ = sum_even(&data);
        });

        time_it("slow_fib", || {
            let _ = algo::slow_fib(fib_n);
        });

        time_it("slow_dedup", || {
            let _ = algo::slow_dedup(&dedup_data);
        });

        time_it("race_increment", || {
            let _ = concurrency::race_increment(iterations, threads_count);
        });
    }
}

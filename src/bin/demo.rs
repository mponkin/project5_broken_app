use broken_app::{algo, concurrency, leak_buffer, sum_even};

fn main() {
    let nums = (1..100000000).collect::<Vec<_>>();
    println!("sum_even: {}", sum_even(&nums));

    let data = (1..100000000).map(|n| (n & 0xFF) as u8).collect::<Vec<_>>();
    println!("non-zero bytes: {}", leak_buffer(&data));

    let fib_n = 41;
    let fib = algo::slow_fib(fib_n);
    println!("fib({fib_n}): {fib}");

    let nums = (1..60000).collect::<Vec<_>>();
    let uniq = algo::slow_dedup(&nums);
    println!("dedup len: {}", uniq.len());

    let iterations = 1000000;
    let threads = 4;
    let count = concurrency::race_increment(iterations, threads);
    println!("race_increment count {count}");
}

use std::collections::HashSet;

pub fn slow_dedup(values: &[u64]) -> Vec<u64> {
    let mut unique = values
        .iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .copied()
        .collect::<Vec<_>>();

    unique.sort_unstable();

    unique
}

pub fn slow_fib(n: u64) -> u64 {
    match n {
        trivial if trivial < 2 => trivial,
        other => {
            let mut a = 0;
            let mut b = 1;
            for _ in 2..=other {
                let next = a + b;
                a = b;
                b = next;
            }
            b
        }
    }
}

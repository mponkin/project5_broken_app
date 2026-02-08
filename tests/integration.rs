use broken_app::{algo, leak_buffer, normalize, sum_even};

#[test]
fn sums_even_numbers() {
    let nums = [1, 2, 3, 4];
    // Ожидаем корректное суммирование: 2 + 4 = 6.
    assert_eq!(sum_even(&nums), 6);
}

#[test]
fn sums_even_numbers_empty() {
    let nums = [];
    assert_eq!(sum_even(&nums), 0);
}

#[test]
fn sums_even_numbers_start_with_even() {
    let nums = [2, 3, 4, 5];
    assert_eq!(sum_even(&nums), 6);
}

#[test]
fn counts_non_zero_bytes() {
    let data = [0_u8, 1, 0, 2, 3];
    assert_eq!(leak_buffer(&data), 3);
}

#[test]
fn dedup_preserves_uniques() {
    let uniq = algo::slow_dedup(&[5, 5, 1, 2, 2, 3]);
    assert_eq!(uniq, vec![1, 2, 3, 5]); // порядок и состав важны
}

#[test]
fn fib_small_numbers() {
    assert_eq!(algo::slow_fib(10), 55);
}

#[test]
fn normalize_simple() {
    assert_eq!(normalize(" Hello World "), "helloworld");
}

#[test]
fn normalize_with_tab() {
    assert_eq!(normalize(" Hello \t World "), "helloworld");
}

#[test]
fn averages_only_positive() {
    let nums = [-5, 5, 15];
    // Ожидается (5 + 15) / 2 = 10, но текущая реализация делит на все элементы.
    assert!((broken_app::average_positive(&nums) - 10.0).abs() < f64::EPSILON);
}

#[test]
fn averages_only_positive_empty_array() {
    let nums = [];
    assert!((broken_app::average_positive(&nums) - 0.0).abs() < f64::EPSILON);
}

#[test]
fn averages_only_positive_only_negatives() {
    let nums = [-5, -5, -15];
    assert!((broken_app::average_positive(&nums) - 0.0).abs() < f64::EPSILON);
}

#[test]
fn use_after_free() {
    let use_after_free_result = broken_app::use_after_free();
    assert_eq!(use_after_free_result, 84);
}

#[test]
fn race_increment_counts_correct() {
    let iterations = 300;
    let threads = 4;

    assert_eq!(
        broken_app::concurrency::race_increment(iterations, threads),
        (iterations * threads) as u64
    )
}

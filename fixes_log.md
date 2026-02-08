# Журнал исправлений
## 1. Поиск и исправление явных крашей и ошибок логики

### Сбор информации
Запуск `cargo test` приводит к падению тестов в зависимости от порядка их запуска. Приводит к логам вида

```
     Running tests/integration.rs (target/debug/deps/integration-f368c4363e590c2a)

running 6 tests
test counts_non_zero_bytes ... 
thread 'sums_even_numbers' (5380) panicked at src/lib.rs:11:29:
unsafe precondition(s) violated: slice::get_unchecked requires that the index is within the slice

This indicates a bug in the program. This Undefined Behavior check is optional, and cannot be relied on for safety.
thread caused non-unwinding panic. aborting.
error: test failed, to rerun pass `--test integration`

Caused by:
  process didn't exit successfully: `/mnt/d/_dev/rust/project5_broken_app/target/debug/deps/integration-f368c4363e590c2a` (signal: 6, SIGABRT: process abort signal)
```

Запуск `cargo +nightly miri test`

```
     Running tests/integration.rs (target/miri/x86_64-unknown-linux-gnu/debug/deps/integration-2e7be9085bf6b1f8)

running 6 tests
test averages_only_positive ... FAILED
test counts_non_zero_bytes ... ok
test dedup_preserves_uniques ... ok
test fib_small_numbers ... ok
test normalize_simple ... ok
test sums_even_numbers ... error: Undefined Behavior: `assume` called with `false`
 --> src/lib.rs:11:21
  |
  = note: Undefined Behavior occurred here
  |
  = help: this indicates a bug in the program: it performed an invalid operation, and caused Undefined Behavior
  = help: see https://doc.rust-lang.org/nightly/reference/behavior-considered-undefined.html for further information
  = note: this is on thread `sums_even_numbe`
  = note: stack backtrace:
          0: broken_app::sum_even
              at src/lib.rs:11:22: 11:47
          1: sums_even_numbers
              at tests/integration.rs:7:16: 7:31
          2: sums_even_numbers::{closure#0}
              at tests/integration.rs:4:23: 4:23

note: some details are omitted, run with `MIRIFLAGS=-Zmiri-backtrace=full` for a verbose backtrace

error: aborting due to 1 previous error

error: test failed, to rerun pass `--test integration`

Caused by:
  process didn't exit successfully: `/home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/bin/cargo-miri runner /mnt/d/_dev/rust/project5_broken_app/target/miri/x86_64-unknown-linux-gnu/debug/deps/integration-2e7be9085bf6b1f8` (exit status: 1)
```

Аналогично, valgrind и санитайзеры не могут полностью провести тест из-за падения приложения, необходимо сначала исправить краши.

Так же, сравнение поведения с `reference_app` выявило 2 проблемы - некорректная нормализация строк (`src/lib.rs` `normalize`) и наличие гонки данных в `src/concurency.rs`.

Гонка данных намеренно проигнорирована, чтобы потом санитайзеру было что находить

### Правки
1. `src/lib.rs` `sum_even` исправлен выход за пределы массива
2. `src/lib.rs` `average_positive` исправлена логика подсчета суммы
3. `src/lib.rs` `normalize` исправлена логика нормализации

### Дополнительные тесты
1. для функции `sum_even` добавлены тесты на пустом массиве и на массиве, начинающемся с четного числа
2. для функции `average_positive` добавлены тесты на пустом массиве и на массиве, содержащем только отрицательные числа
3. для функции `normalize` добавлен тест на нормализацию табуляции

### Результат
Лог `cargo test`
```
     Running tests/integration.rs (target/debug/deps/integration-f368c4363e590c2a)

running 11 tests
test averages_only_positive ... ok
test averages_only_positive_empty_array ... ok
test averages_only_positive_only_negatives ... ok
test counts_non_zero_bytes ... ok
test dedup_preserves_uniques ... ok
test fib_small_numbers ... ok
test normalize_simple ... ok
test normalize_with_tab ... ok
test sums_even_numbers ... ok
test sums_even_numbers_empty ... ok
test sums_even_numbers_start_with_even ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s 

   Doc-tests broken_app

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s  
```

Тесты успешно проходят, можно переходить к поиску неявных проблем.



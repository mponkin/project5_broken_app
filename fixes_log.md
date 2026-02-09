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

> Гонка данных намеренно проигнорирована, чтобы потом санитайзеру было что находить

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

## 2. Поиск и исправление ошибок/утечек памяти

### Ошибка в функции leak_buffer

#### Запуск `cargo +nightly miri test`

```
     Running tests/integration.rs (target/miri/x86_64-unknown-linux-gnu/debug/deps/integration-2e7be9085bf6b1f8)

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

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.32s

error: memory leaked: alloc57331 (Rust heap, size: 5, align: 1), allocated here:
   --> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:449:41
    |
449 |             AllocInit::Uninitialized => alloc.allocate(layout),
    |                                         ^^^^^^^^^^^^^^^^^^^^^^
    |
    = note: stack backtrace:
            0: alloc::raw_vec::RawVecInner::try_allocate_in
                at /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:449:41: 449:63
            1: alloc::raw_vec::RawVecInner::with_capacity_in
                at /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:418:15: 418:92
            2: alloc::raw_vec::RawVec::<u8>::with_capacity_in
                at /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:177:20: 177:77
            3: std::vec::Vec::<u8>::with_capacity_in
                at /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:967:20: 967:61
            4: <u8 as std::slice::<impl [T]>::to_vec_in::ConvertVec>::to_vec::<std::alloc::Global>
                at /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/slice.rs:448:29: 448:62
            5: std::slice::<impl [u8]>::to_vec_in::<std::alloc::Global>
                at /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/slice.rs:400:16: 400:38
            6: std::slice::<impl [u8]>::to_vec
                at /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/slice.rs:376:9: 376:31
            7: broken_app::leak_buffer
                at src/lib.rs:20:17: 20:31
            8: counts_non_zero_bytes
                at tests/integration.rs:25:16: 25:34
            9: counts_non_zero_bytes::{closure#0}
                at tests/integration.rs:23:27: 23:27

note: some details are omitted, run with `MIRIFLAGS=-Zmiri-backtrace=full` for a verbose backtrace

note: set `MIRIFLAGS=-Zmiri-ignore-leaks` to disable this check

error: aborting due to 1 previous error
```

#### Запуск valgrind 
Команда, предложенная в задании (`valgrind --leak-check=full cargo test --tests`), проблем не находит.

Поиск в интернете подсказывает альтернативное решение - сборку артефакта тестов без запуска и его анализ
```
cargo test --no-run
valgrind --leak-check=full --show-leak-kinds=definite $(ls -t target/debug/deps/integration-* | head -n 1)
```

Результат запуска

```
==9684== 
==9684== HEAP SUMMARY:
==9684==     in use at exit: 549 bytes in 2 blocks
==9684==   total heap usage: 917 allocs, 915 frees, 106,845 bytes allocated
==9684==
==9684== 5 bytes in 1 blocks are definitely lost in loss record 1 of 2
==9684==    at 0x4846828: malloc (in /usr/libexec/valgrind/vgpreload_memcheck-amd64-linux.so)
==9684==    by 0x1C8A6E: alloc::raw_vec::RawVecInner<A>::try_allocate_in (in /mnt/d/_dev/rust/project5_broken_app/target/debug/deps/integration-f368c4363e590c2a)
==9684==    by 0x180837: alloc::raw_vec::RawVecInner<A>::with_capacity_in (mod.rs:419)
==9684==    by 0x185DE3: with_capacity_in<u8, alloc::alloc::Global> (mod.rs:187)
==9684==    by 0x185DE3: with_capacity_in<u8, alloc::alloc::Global> (mod.rs:913)
==9684==    by 0x185DE3: <T as alloc::slice::<impl [T]>::to_vec_in::ConvertVec>::to_vec (slice.rs:447)
==9684==    by 0x185D8B: to_vec_in<u8, alloc::alloc::Global> (slice.rs:400)
==9684==    by 0x185D8B: alloc::slice::<impl [T]>::to_vec (slice.rs:376)
==9684==    by 0x17F76C: broken_app::leak_buffer (lib.rs:20)
==9684==    by 0x13FD0C: integration::counts_non_zero_bytes (integration.rs:25)
==9684==    by 0x140786: integration::counts_non_zero_bytes::{{closure}} (integration.rs:23)
==9684==    by 0x13F005: core::ops::function::FnOnce::call_once (function.rs:250)
==9684==    by 0x15F69A: call_once<fn() -> core::result::Result<(), alloc::string::String>, ()> (function.rs:250)
==9684==    by 0x15F69A: test::__rust_begin_short_backtrace (lib.rs:663)
==9684==    by 0x173029: {closure#0} (lib.rs:686)
==9684==    by 0x173029: call_once<core::result::Result<(), alloc::string::String>, test::run_test_in_process::{closure_env#0}> (unwind_safe.rs:274)
==9684==    by 0x173029: do_call<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>, core::result::Result<(), alloc::string::String>> (panicking.rs:581)
==9684==    by 0x173029: catch_unwind<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>> (panicking.rs:544)
==9684==    by 0x173029: catch_unwind<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>, core::result::Result<(), alloc::string::String>> (panic.rs:359)
==9684==    by 0x173029: run_test_in_process (lib.rs:686)
==9684==    by 0x173029: test::run_test::{{closure}} (lib.rs:607)
==9684==    by 0x14D2C3: {closure#1} (lib.rs:637)
==9684==    by 0x14D2C3: std::sys::backtrace::__rust_begin_short_backtrace (backtrace.rs:160)
==9684==
==9684== LEAK SUMMARY:
==9684==    definitely lost: 5 bytes in 1 blocks
==9684==    indirectly lost: 0 bytes in 0 blocks
==9684==      possibly lost: 0 bytes in 0 blocks
==9684==    still reachable: 544 bytes in 1 blocks
==9684==         suppressed: 0 bytes in 0 blocks
==9684== Reachable blocks (those to which a pointer was found) are not shown.
==9684== To see them, rerun with: --leak-check=full --show-leak-kinds=all
==9684==
==9684== For lists of detected and suppressed errors, rerun with: -s
==9684== ERROR SUMMARY: 1 errors from 1 contexts (suppressed: 0 from 0)
```

#### ASan
Команда `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-Z sanitizer=address" cargo +nightly test --test integration -Zbuild-std --target x86_64-unknown-linux-gnu`

```
==9923==ERROR: LeakSanitizer: detected memory leaks

Direct leak of 5 byte(s) in 1 object(s) allocated from:
    #0 0x560e40791ec4 in malloc /rustc/llvm/src/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:67:3
    #1 0x560e4098821b in <std::alloc::System as core::alloc::global::GlobalAlloc>::alloc /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/alloc/unix.rs:14:22
    #2 0x560e40aea8de in __rustc::__rdl_alloc /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/alloc.rs:455:20
    #3 0x560e40c45f9c in <alloc::alloc::Global>::alloc_impl_runtime /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:190:73
    #4 0x560e40c456ea in <alloc::alloc::Global>::alloc_impl /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:312:9
    #5 0x560e40c4eb7c in <alloc::raw_vec::RawVecInner>::with_capacity_in /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:418:15
    #6 0x560e40c4d7a9 in <alloc::raw_vec::RawVec<u8>>::with_capacity_in /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:177:20
    #7 0x560e40c451eb in <[u8]>::to_vec_in::<alloc::alloc::Global> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/slice.rs:400:16
    #8 0x560e407c120e in integration::counts_non_zero_bytes /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:25:16 
    #9 0x560e407c2c76 in integration::counts_non_zero_bytes::{closure#0} /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:23:27
    #10 0x560e4082e57a in <test::types::RunnableTest>::run /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:145:40
    #11 0x560e407d7da2 in test::run_test_in_process::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:74
    #12 0x560e408a5262 in <core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9
    #13 0x560e4084b215 in std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40
    #14 0x560e4085fcaa in __rust_try test.55d570b6a0338093-cgu.09
    #15 0x560e40848ce3 in std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14
    #16 0x560e407dbb8a in test::run_test_in_process /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:27
    #17 0x560e407d986a in test::run_test::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:607:43
    #18 0x560e407da032 in test::run_test::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:637:41
    #19 0x560e40839f8d in std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18
    #20 0x560e408a50fe in <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9
    #21 0x560e4084af85 in std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40
    #22 0x560e4085fcaa in __rust_try test.55d570b6a0338093-cgu.09
    #23 0x560e40848b52 in std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14
    #24 0x560e408a6e58 in std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26      
    #25 0x560e407f0efe in <std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
    #26 0x560e409f6d4e in <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17
    #27 0x560e4078f7d6 in asan_thread_start(void*) /rustc/llvm/src/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:246:28
```

### Ошибка в функции use_after_free

Добавлен тест на результат данной функции

#### Miri
```
running 12 tests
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
test use_after_free ... error: Undefined Behavior: memory access failed: alloc106468 has been freed, so this pointer is dangling
  --> src/lib.rs:51:11
   |
51 |     val + *raw
   |           ^^^^ Undefined Behavior occurred here
   |
   = help: this indicates a bug in the program: it performed an invalid operation, and caused Undefined Behavior
   = help: see https://doc.rust-lang.org/nightly/reference/behavior-considered-undefined.html for further information       
help: alloc106468 was allocated here:
  --> src/lib.rs:47:13
   |
47 |     let b = Box::new(42_i32);
   |             ^^^^^^^^^^^^^^^^
help: alloc106468 was deallocated here:
  --> src/lib.rs:50:5
   |
50 |     drop(Box::from_raw(raw));
   |     ^^^^^^^^^^^^^^^^^^^^^^^^
   = note: this is on thread `use_after_free`
   = note: stack backtrace:
           0: broken_app::use_after_free
               at src/lib.rs:51:11: 51:15
           1: use_after_free
               at tests/integration.rs:70:42: 70:70
           2: use_after_free::{closure#0}
               at tests/integration.rs:69:20: 69:20
```
#### Valgrind
```
Thread 13 use_after_free:
==11008== Invalid read of size 4
==11008==    at 0x17F9B1: broken_app::use_after_free (lib.rs:51)
==11008==    by 0x13FB19: integration::use_after_free (integration.rs:70)
==11008==    by 0x1407D6: integration::use_after_free::{{closure}} (integration.rs:69)
==11008==    by 0x13F0B5: core::ops::function::FnOnce::call_once (function.rs:250)
==11008==    by 0x15F7DA: call_once<fn() -> core::result::Result<(), alloc::string::String>, ()> (function.rs:250)
==11008==    by 0x15F7DA: test::__rust_begin_short_backtrace (lib.rs:663)
==11008==    by 0x173169: {closure#0} (lib.rs:686)
==11008==    by 0x173169: call_once<core::result::Result<(), alloc::string::String>, test::run_test_in_process::{closure_env#0}> (unwind_safe.rs:274)
==11008==    by 0x173169: do_call<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>, core::result::Result<(), alloc::string::String>> (panicking.rs:581)
==11008==    by 0x173169: catch_unwind<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>> (panicking.rs:544)
==11008==    by 0x173169: catch_unwind<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>, core::result::Result<(), alloc::string::String>> (panic.rs:359)
==11008==    by 0x173169: run_test_in_process (lib.rs:686)
==11008==    by 0x173169: test::run_test::{{closure}} (lib.rs:607)
==11008==    by 0x14D403: {closure#1} (lib.rs:637)
==11008==    by 0x14D403: std::sys::backtrace::__rust_begin_short_backtrace (backtrace.rs:160)
==11008==    by 0x150D31: {closure#0}<test::run_test::{closure_env#1}, ()> (lifecycle.rs:92)
==11008==    by 0x150D31: call_once<(), std::thread::lifecycle::spawn_unchecked::{closure#1}::{closure_env#0}<test::run_test::{closure_env#1}, ()>> (unwind_safe.rs:274)
==11008==    by 0x150D31: do_call<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked::{closure#1}::{closure_env#0}<test::run_test::{closure_env#1}, ()>>, ()> (panicking.rs:581)
==11008==    by 0x150D31: catch_unwind<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked::{closure#1}::{closure_env#0}<test::run_test::{closure_env#1}, ()>>> (panicking.rs:544)
==11008==    by 0x150D31: catch_unwind<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked::{closure#1}::{closure_env#0}<test::run_test::{closure_env#1}, ()>>, ()> (panic.rs:359)
==11008==    by 0x150D31: {closure#1}<test::run_test::{closure_env#1}, ()> (lifecycle.rs:90)
==11008==    by 0x150D31: core::ops::function::FnOnce::call_once{{vtable.shim}} (function.rs:250)
==11008==    by 0x19982E: call_once<(), (dyn core::ops::function::FnOnce<(), Output=()> + core::marker::Send), alloc::alloc::Global> (boxed.rs:2206)
==11008==    by 0x19982E: std::sys::thread::unix::Thread::new::thread_start (unix.rs:118)
==11008==    by 0x492AAA3: start_thread (pthread_create.c:447)
==11008==    by 0x49B7A63: clone (clone.S:100)
==11008==  Address 0x4aca5a0 is 0 bytes inside a block of size 4 free'd
==11008==    at 0x484988F: free (in /usr/libexec/valgrind/vgpreload_memcheck-amd64-linux.so)
==11008==    by 0x183DFB: dealloc (alloc.rs:115)
==11008==    by 0x183DFB: <alloc::alloc::Global as core::alloc::Allocator>::deallocate (alloc.rs:272)
==11008==    by 0x185D36: <alloc::boxed::Box<T,A> as core::ops::drop::Drop>::drop (boxed.rs:1887)
==11008==    by 0x185C28: core::ptr::drop_in_place<alloc::boxed::Box<i32>> (mod.rs:805)
==11008==    by 0x18399D: core::mem::drop (mod.rs:967)
==11008==    by 0x17F95C: broken_app::use_after_free (lib.rs:50)
==11008==    by 0x13FB19: integration::use_after_free (integration.rs:70)
==11008==    by 0x1407D6: integration::use_after_free::{{closure}} (integration.rs:69)
==11008==    by 0x13F0B5: core::ops::function::FnOnce::call_once (function.rs:250)
==11008==    by 0x15F7DA: call_once<fn() -> core::result::Result<(), alloc::string::String>, ()> (function.rs:250)
==11008==    by 0x15F7DA: test::__rust_begin_short_backtrace (lib.rs:663)
==11008==    by 0x173169: {closure#0} (lib.rs:686)
==11008==    by 0x173169: call_once<core::result::Result<(), alloc::string::String>, test::run_test_in_process::{closure_env#0}> (unwind_safe.rs:274)
==11008==    by 0x173169: do_call<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>, core::result::Result<(), alloc::string::String>> (panicking.rs:581)
==11008==    by 0x173169: catch_unwind<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>> (panicking.rs:544)
==11008==    by 0x173169: catch_unwind<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>, core::result::Result<(), alloc::string::String>> (panic.rs:359)
==11008==    by 0x173169: run_test_in_process (lib.rs:686)
==11008==    by 0x173169: test::run_test::{{closure}} (lib.rs:607)
==11008==    by 0x14D403: {closure#1} (lib.rs:637)
==11008==    by 0x14D403: std::sys::backtrace::__rust_begin_short_backtrace (backtrace.rs:160)
==11008==  Block was alloc'd at
==11008==    at 0x4846828: malloc (in /usr/libexec/valgrind/vgpreload_memcheck-amd64-linux.so)
==11008==    by 0x183CAF: alloc (alloc.rs:95)
==11008==    by 0x183CAF: alloc::alloc::Global::alloc_impl (alloc.rs:190)
==11008==    by 0x183B84: allocate (alloc.rs:251)
==11008==    by 0x183B84: alloc::alloc::exchange_malloc (alloc.rs:352)
==11008==    by 0x17F8C8: new<i32> (boxed.rs:265)
==11008==    by 0x17F8C8: broken_app::use_after_free (lib.rs:47)
==11008==    by 0x13FB19: integration::use_after_free (integration.rs:70)
==11008==    by 0x1407D6: integration::use_after_free::{{closure}} (integration.rs:69)
==11008==    by 0x13F0B5: core::ops::function::FnOnce::call_once (function.rs:250)
==11008==    by 0x15F7DA: call_once<fn() -> core::result::Result<(), alloc::string::String>, ()> (function.rs:250)
==11008==    by 0x15F7DA: test::__rust_begin_short_backtrace (lib.rs:663)
==11008==    by 0x173169: {closure#0} (lib.rs:686)
==11008==    by 0x173169: call_once<core::result::Result<(), alloc::string::String>, test::run_test_in_process::{closure_env#0}> (unwind_safe.rs:274)
==11008==    by 0x173169: do_call<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>, core::result::Result<(), alloc::string::String>> (panicking.rs:581)
==11008==    by 0x173169: catch_unwind<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>> (panicking.rs:544)
==11008==    by 0x173169: catch_unwind<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure_env#0}>, core::result::Result<(), alloc::string::String>> (panic.rs:359)
==11008==    by 0x173169: run_test_in_process (lib.rs:686)
==11008==    by 0x173169: test::run_test::{{closure}} (lib.rs:607)
==11008==    by 0x14D403: {closure#1} (lib.rs:637)
==11008==    by 0x14D403: std::sys::backtrace::__rust_begin_short_backtrace (backtrace.rs:160)
==11008==    by 0x150D31: {closure#0}<test::run_test::{closure_env#1}, ()> (lifecycle.rs:92)
==11008==    by 0x150D31: call_once<(), std::thread::lifecycle::spawn_unchecked::{closure#1}::{closure_env#0}<test::run_test::{closure_env#1}, ()>> (unwind_safe.rs:274)
==11008==    by 0x150D31: do_call<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked::{closure#1}::{closure_env#0}<test::run_test::{closure_env#1}, ()>>, ()> (panicking.rs:581)
==11008==    by 0x150D31: catch_unwind<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked::{closure#1}::{closure_env#0}<test::run_test::{closure_env#1}, ()>>> (panicking.rs:544)
==11008==    by 0x150D31: catch_unwind<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked::{closure#1}::{closure_env#0}<test::run_test::{closure_env#1}, ()>>, ()> (panic.rs:359)
==11008==    by 0x150D31: {closure#1}<test::run_test::{closure_env#1}, ()> (lifecycle.rs:90)
==11008==    by 0x150D31: core::ops::function::FnOnce::call_once{{vtable.shim}} (function.rs:250)
==11008==    by 0x19982E: call_once<(), (dyn core::ops::function::FnOnce<(), Output=()> + core::marker::Send), alloc::alloc::Global> (boxed.rs:2206)
==11008==    by 0x19982E: std::sys::thread::unix::Thread::new::thread_start (unix.rs:118)
==11008==
```
#### Asan
```
==11116==ERROR: AddressSanitizer: heap-use-after-free on address 0x7b7027fe40d0 at pc 0x5565b3ad1690 bp 0x7b50251f8850 sp 0x7b50251f8848
READ of size 4 at 0x7b7027fe40d0 thread T12
test dedup_preserves_uniques ... ok
test normalize_simple ... ok
test normalize_with_tab ... ok
test sums_even_numbers_empty ... ok
test sums_even_numbers_start_with_even ... ok
test sums_even_numbers ... ok
    #0 0x5565b3ad168f in broken_app::use_after_free /mnt/d/_dev/rust/project5_broken_app/src/lib.rs:51:11
    #1 0x5565b39325fa in integration::use_after_free /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:70:42        
    #2 0x5565b39348b6 in integration::use_after_free::{closure#0} /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:69:20
    #3 0x5565b39366d5 in <integration::use_after_free::{closure#0} as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
    #4 0x5565b396cab1 in <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
    #5 0x5565b3939183 in test::__rust_begin_short_backtrace::<core::result::Result<(), alloc::string::String>, fn() -> core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:663:18
    #6 0x5565b39a02ea in <test::types::RunnableTest>::run /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:145:40
    #7 0x5565b3949b12 in test::run_test_in_process::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:74
    #8 0x5565b3a16fd2 in <core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9
    #9 0x5565b39bcf85 in std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40
    #10 0x5565b39d1a1a in __rust_try test.55d570b6a0338093-cgu.09
    #11 0x5565b39bb69b in std::panicking::catch_unwind::<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19
    #12 0x5565b39baa53 in std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14
    #13 0x5565b394d8fa in test::run_test_in_process /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:27
    #14 0x5565b394b5da in test::run_test::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:607:43
    #15 0x5565b394bda2 in test::run_test::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:637:41
    #16 0x5565b39abcfd in std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18
    #17 0x5565b3a191ad in std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:91:13
    #18 0x5565b3a16e6e in <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9
    #19 0x5565b39bccf5 in std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40
    #20 0x5565b39d1a1a in __rust_try test.55d570b6a0338093-cgu.09
    #21 0x5565b39bba88 in std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19
    #22 0x5565b39ba8c2 in std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14
    #23 0x5565b3a18bc8 in std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26      
    #24 0x5565b3962c6e in <std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
    #25 0x5565b3c918a8 in <alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2206:9
    #26 0x5565b3b6a88e in <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17
    #27 0x5565b3901376 in asan_thread_start(void*) /rustc/llvm/src/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:246:28
    #28 0x7f5028bd6aa3 in start_thread nptl/pthread_create.c:447:8
    #29 0x7f5028c63c6b in clone3 misc/../sysdeps/unix/sysv/linux/x86_64/clone3.S:78

0x7b7027fe40d0 is located 0 bytes inside of 4-byte region [0x7b7027fe40d0,0x7b7027fe40d4)
freed by thread T12 here:
    #0 0x5565b39037c6 in free /rustc/llvm/src/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:51:3
    #1 0x5565b3afbde8 in <std::alloc::System as core::alloc::global::GlobalAlloc>::dealloc /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/alloc/unix.rs:48:18
    #2 0x5565b3ad5d9c in <alloc::alloc::Global>::deallocate_impl_runtime /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:209:22
    #3 0x5565b3ad5a68 in <alloc::alloc::Global>::deallocate_impl /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:324:9
    #4 0x5565b3ad4bc1 in core::ptr::drop_in_place::<alloc::boxed::Box<i32>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ptr/mod.rs:805:1
    #5 0x5565b3ad1604 in broken_app::use_after_free /mnt/d/_dev/rust/project5_broken_app/src/lib.rs:50:5
    #6 0x5565b39348b6 in integration::use_after_free::{closure#0} /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:69:20
    #7 0x5565b39a02ea in <test::types::RunnableTest>::run /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:145:40
    #8 0x5565b3949b12 in test::run_test_in_process::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:74
    #9 0x5565b3a16fd2 in <core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9
    #10 0x5565b39bcf85 in std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40
    #11 0x5565b39d1a1a in __rust_try test.55d570b6a0338093-cgu.09
    #12 0x5565b39baa53 in std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14
    #13 0x5565b394d8fa in test::run_test_in_process /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:27
    #14 0x5565b394b5da in test::run_test::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:607:43
    #15 0x5565b394bda2 in test::run_test::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:637:41
    #16 0x5565b39abcfd in std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18
    #17 0x5565b3a16e6e in <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9
    #18 0x5565b39bccf5 in std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40
    #19 0x5565b39d1a1a in __rust_try test.55d570b6a0338093-cgu.09
    #20 0x5565b39ba8c2 in std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14
    #21 0x5565b3a18bc8 in std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26      
    #22 0x5565b3962c6e in <std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
    #23 0x5565b3b6a88e in <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17
    #24 0x5565b3901376 in asan_thread_start(void*) /rustc/llvm/src/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:246:28

previously allocated by thread T12 here:
    #0 0x5565b3903a64 in malloc /rustc/llvm/src/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:67:3
    #1 0x5565b3afbd5b in <std::alloc::System as core::alloc::global::GlobalAlloc>::alloc /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/alloc/unix.rs:14:22
    #2 0x5565b3c5e41e in __rustc::__rdl_alloc /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/alloc.rs:455:20
    #3 0x5565b3ad5b9c in <alloc::alloc::Global>::alloc_impl_runtime /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:190:73
    #4 0x5565b3ad5a2a in <alloc::alloc::Global>::alloc_impl /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/alloc.rs:312:9
    #5 0x5565b39348b6 in integration::use_after_free::{closure#0} /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:69:20
    #6 0x5565b39a02ea in <test::types::RunnableTest>::run /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:145:40
    #7 0x5565b3949b12 in test::run_test_in_process::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:74
    #8 0x5565b3a16fd2 in <core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9
    #9 0x5565b39bcf85 in std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40
    #10 0x5565b39d1a1a in __rust_try test.55d570b6a0338093-cgu.09
    #11 0x5565b39baa53 in std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14
    #12 0x5565b394d8fa in test::run_test_in_process /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:27
    #13 0x5565b394b5da in test::run_test::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:607:43
    #14 0x5565b394bda2 in test::run_test::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:637:41
    #15 0x5565b39abcfd in std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18
    #16 0x5565b3a16e6e in <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9
    #17 0x5565b39bccf5 in std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40
    #18 0x5565b39d1a1a in __rust_try test.55d570b6a0338093-cgu.09
    #19 0x5565b39ba8c2 in std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14
    #20 0x5565b3a18bc8 in std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26      
    #21 0x5565b3962c6e in <std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5
    #22 0x5565b3b6a88e in <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17
    #23 0x5565b3901376 in asan_thread_start(void*) /rustc/llvm/src/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:246:28

Thread T12 created by T0 here:
    #0 0x5565b38e7271 in pthread_create /rustc/llvm/src/llvm-project/compiler-rt/lib/asan/asan_interceptors.cpp:257:3
    #1 0x5565b3b67779 in <std::sys::thread::unix::Thread>::new /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:98:19
    #2 0x5565b3a17e01 in std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:137:26
    #3 0x5565b3a49bc1 in <std::thread::builder::Builder>::spawn_unchecked::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/builder.rs:261:32
    #4 0x5565b3a49e3c in <std::thread::builder::Builder>::spawn::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/builder.rs:191:23
    #5 0x5565b39500ac in test::run_test /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:637:27
    #6 0x5565b393c827 in test::run_tests::<test::console::run_tests_console::{closure#2}> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:447:21
    #7 0x5565b39c2877 in test::console::run_tests_console /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/console.rs:327:5
    #8 0x5565b3939ef5 in test::test_main_with_exit_callback::<test::test_main::{closure#0}> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:160:19
    #9 0x5565b3950edd in test::test_main /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:101:5
    #10 0x5565b394d0e6 in test::test_main_static /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:183:5
    #11 0x5565b3932532 in integration::main /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:1
    #12 0x5565b3b3804a in std::panic::catch_unwind::<&dyn core::ops::function::Fn<(), Output = i32> + core::marker::Sync + core::panic::unwind_safe::RefUnwindSafe, i32> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14
    #13 0x5565b3b1cc55 in std::panicking::catch_unwind::do_call::<std::rt::lang_start_internal::{closure#0}, isize> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40
    #14 0x5565b3b31bfa in __rust_try std.e7a9e5be3adb6d46-cgu.02
    #15 0x5565b3b37fbb in std::panic::catch_unwind::<std::rt::lang_start_internal::{closure#0}, isize> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14
    #16 0x5565b3d3d2d2 in std::rt::lang_start_internal /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/rt.rs:171:5
    #17 0x5565b3934ccf in std::rt::lang_start::<()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/rt.rs:205:5
    #18 0x5565b3933acd in main (/mnt/d/_dev/rust/project5_broken_app/target/x86_64-unknown-linux-gnu/debug/deps/integration-b6a26dabc36eefb3+0x354acd) (BuildId: e4b3f9f19e18b1a734cb6b402c2de0d9ddbe83d1)
    #19 0x7f5028b6428a in __libc_start_main csu/../csu/libc-start.c:360:3
    #20 0x5565b3875c44 in _start (/mnt/d/_dev/rust/project5_broken_app/target/x86_64-unknown-linux-gnu/debug/deps/integration-b6a26dabc36eefb3+0x296c44) (BuildId: e4b3f9f19e18b1a734cb6b402c2de0d9ddbe83d1)

SUMMARY: AddressSanitizer: heap-use-after-free /mnt/d/_dev/rust/project5_broken_app/src/lib.rs:51:11 in broken_app::use_after_free
Shadow bytes around the buggy address:
  0x7b7027fe3e00: fa fa fd fa fa fa fd fa fa fa fd fd fa fa fd fd
  0x7b7027fe3e80: fa fa fd fa fa fa fd fa fa fa fd fd fa fa fd fa
  0x7b7027fe3f00: fa fa fd fa fa fa fd fd fa fa fd fa fa fa fd fa
  0x7b7027fe3f80: fa fa fd fd fa fa fd fa fa fa fd fa fa fa fd fd
  0x7b7027fe4000: fa fa fd fa fa fa fd fd fa fa fd fd fa fa fd fa
=>0x7b7027fe4080: fa fa fd fd fa fa fd fd fa fa[fd]fa fa fa fa fa
  0x7b7027fe4100: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x7b7027fe4180: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x7b7027fe4200: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x7b7027fe4280: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x7b7027fe4300: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
Shadow byte legend (one shadow byte represents 8 application bytes):
  Addressable:           00
  Partially addressable: 01 02 03 04 05 06 07
  Heap left redzone:       fa
  Freed heap region:       fd
  Stack left redzone:      f1
  Stack mid redzone:       f2
  Stack right redzone:     f3
  Stack after return:      f5
  Stack use after scope:   f8
  Global redzone:          f9
  Global init order:       f6
  Poisoned by user:        f7
  Container overflow:      fc
  Array cookie:            ac
  Intra object redzone:    bb
  ASan internal:           fe
  Left alloca redzone:     ca
  Right alloca redzone:    cb
==11116==ABORTING
```

### Итоги правок
В `src/lib.rs` исправлена функции `leak_buffer` и `use_after_free`, добавлены тесты. Тесты проходят, Miri, Valgrind и Asan проблем не находят.

## 3. Поиск и исправление гонок данных

Добавлен тест для функции `src/concurrency.rs` `race_increment` - стандартные тесты иногда проходят, а иногда нет из-за появления гонки данных

Логи инструментов

#### Miri
```
test race_increment_counts_correct ... error: Undefined Behavior: Data race detected between (1) non-atomic write on thread `unnamed-10` and (2) non-atomic read on thread `unnamed-11` at alloc87288
  --> src/concurrency.rs:15:21
   |
15 |                     COUNTER += 1;
   |                     ^^^^^^^^^^^^ (2) just happened here
   |
help: and (1) occurred earlier here
  --> src/concurrency.rs:15:21
   |
15 |                     COUNTER += 1;
   |                     ^^^^^^^^^^^^
   = help: this indicates a bug in the program: it performed an invalid operation, and caused Undefined Behavior
   = help: see https://doc.rust-lang.org/nightly/reference/behavior-considered-undefined.html for further information       
   = note: this is on thread `unnamed-11`
note: the current function got called indirectly due to this code
  --> src/concurrency.rs:12:22
   |
12 |           handles.push(thread::spawn(move || {
   |  ______________________^
13 | |             for _ in 0..iterations {
14 | |                 unsafe {
15 | |                     COUNTER += 1;
...  |
18 | |         }));
   | |__________^

note: some details are omitted, run with `MIRIFLAGS=-Zmiri-backtrace=full` for a verbose backtrace

error: aborting due to 1 previous error
```
#### TSan
Команда `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-Z sanitizer=thread" cargo +nightly test --test integration -Zbuild-std --target x86_64-unknown-linux-gnu -- --test-threads=1`
```
WARNING: ThreadSanitizer: data race (pid=12715)
  Read of size 8 at 0x55a84f5e2f90 by thread T11:
    #0 broken_app::concurrency::race_increment::{closure#0} /mnt/d/_dev/rust/project5_broken_app/src/concurrency.rs:15:21 (integration-79d03ec2d79b6de9+0x398671) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #1 std::sys::backtrace::__rust_begin_short_backtrace::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18 (integration-79d03ec2d79b6de9+0x3a1551) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #2 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:91:13 (integration-79d03ec2d79b6de9+0x397cc3) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #3 <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x3a2199) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #4 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x3a1b0f) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #5 __rust_try 5bzzf1mhf3cke90co7zwxqxlz (integration-79d03ec2d79b6de9+0x3a1e98) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #6 std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x3a1783) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #7 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x3a1609) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #8 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26 (integration-79d03ec2d79b6de9+0x3978c2) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #9 <std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x394105) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #10 <alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2206:9 (integration-79d03ec2d79b6de9+0x52b04e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #11 <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17 (integration-79d03ec2d79b6de9+0x4096de) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)

  Previous write of size 8 at 0x55a84f5e2f90 by thread T10:
    #0 broken_app::concurrency::race_increment::{closure#0} /mnt/d/_dev/rust/project5_broken_app/src/concurrency.rs:15:21 (integration-79d03ec2d79b6de9+0x3986d0) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #1 std::sys::backtrace::__rust_begin_short_backtrace::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18 (integration-79d03ec2d79b6de9+0x3a1551) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #2 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:91:13 (integration-79d03ec2d79b6de9+0x397cc3) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #3 <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x3a2199) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #4 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x3a1b0f) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #5 __rust_try 5bzzf1mhf3cke90co7zwxqxlz (integration-79d03ec2d79b6de9+0x3a1e98) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #6 std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x3a1783) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #7 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x3a1609) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #8 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26 (integration-79d03ec2d79b6de9+0x3978c2) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #9 <std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x394105) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #10 <alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2206:9 (integration-79d03ec2d79b6de9+0x52b04e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #11 <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17 (integration-79d03ec2d79b6de9+0x4096de) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)

  Location is global 'broken_app::concurrency::COUNTER' of size 8 at 0x55a84f5e2f90 (integration-79d03ec2d79b6de9+0x1605f90)

  Thread T11 (tid=12727, running) created by thread T9 at:
    #0 pthread_create /rustc/llvm/src/llvm-project/compiler-rt/lib/tsan/rtl/tsan_interceptors_posix.cpp:1078:3 (integration-79d03ec2d79b6de9+0x1b5b5a) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #1 <std::sys::thread::unix::Thread>::new /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:98:19 (integration-79d03ec2d79b6de9+0x40512e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #2 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:137:26 (integration-79d03ec2d79b6de9+0x397453) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #3 <std::thread::builder::Builder>::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/builder.rs:261:32 (integration-79d03ec2d79b6de9+0x39ba97) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #4 <std::thread::builder::Builder>::spawn::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/builder.rs:191:23 (integration-79d03ec2d79b6de9+0x39bbec) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #5 std::thread::functions::spawn::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:131:20 (integration-79d03ec2d79b6de9+0x39b923) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #6 broken_app::concurrency::race_increment /mnt/d/_dev/rust/project5_broken_app/src/concurrency.rs:12:22 (integration-79d03ec2d79b6de9+0x39aa10) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #7 integration::race_increment_counts_correct /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:80:9 (integration-79d03ec2d79b6de9+0x242bf2) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #8 integration::race_increment_counts_correct::{closure#0} /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:75:35 (integration-79d03ec2d79b6de9+0x24419b) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #9 <integration::race_increment_counts_correct::{closure#0} as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x2464c6) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #10 <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x26e36d) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #11 test::__rust_begin_short_backtrace::<core::result::Result<(), alloc::string::String>, fn() -> core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:663:18 (integration-79d03ec2d79b6de9+0x2490ba) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #12 <test::types::RunnableTest>::run /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:145:40 (integration-79d03ec2d79b6de9+0x31dea9) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #13 test::run_test_in_process::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:74 (integration-79d03ec2d79b6de9+0x251be4) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #14 <core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x333c54) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #15 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x2f75da) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #16 __rust_try test.55d570b6a0338093-cgu.09 (integration-79d03ec2d79b6de9+0x302638) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #17 std::panicking::catch_unwind::<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x2f6c63) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #18 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x3181c8) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #19 test::run_test_in_process /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:27 (integration-79d03ec2d79b6de9+0x253ede) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)     
    #20 test::run_test::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:607:43 (integration-79d03ec2d79b6de9+0x252c5b) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)   
    #21 test::run_test::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:637:41 (integration-79d03ec2d79b6de9+0x25315c) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)   
    #22 std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18 (integration-79d03ec2d79b6de9+0x2665d1) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #23 std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:91:13 (integration-79d03ec2d79b6de9+0x363383) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #24 <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x333be9) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #25 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x2f74ef) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #26 __rust_try test.55d570b6a0338093-cgu.09 (integration-79d03ec2d79b6de9+0x302638) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #27 std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x2f6ec3) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #28 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x318149) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #29 std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26 (integration-79d03ec2d79b6de9+0x362192) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #30 <std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x2679e5) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #31 <alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2206:9 (integration-79d03ec2d79b6de9+0x52b04e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #32 <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17 (integration-79d03ec2d79b6de9+0x4096de) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)

  Thread T10 (tid=12726, finished) created by thread T9 at:
    #0 pthread_create /rustc/llvm/src/llvm-project/compiler-rt/lib/tsan/rtl/tsan_interceptors_posix.cpp:1078:3 (integration-79d03ec2d79b6de9+0x1b5b5a) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #1 <std::sys::thread::unix::Thread>::new /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:98:19 (integration-79d03ec2d79b6de9+0x40512e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #2 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:137:26 (integration-79d03ec2d79b6de9+0x397453) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #3 <std::thread::builder::Builder>::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/builder.rs:261:32 (integration-79d03ec2d79b6de9+0x39ba97) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #4 <std::thread::builder::Builder>::spawn::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/builder.rs:191:23 (integration-79d03ec2d79b6de9+0x39bbec) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #5 std::thread::functions::spawn::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:131:20 (integration-79d03ec2d79b6de9+0x39b923) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #6 broken_app::concurrency::race_increment /mnt/d/_dev/rust/project5_broken_app/src/concurrency.rs:12:22 (integration-79d03ec2d79b6de9+0x39aa10) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #7 integration::race_increment_counts_correct /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:80:9 (integration-79d03ec2d79b6de9+0x242bf2) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #8 integration::race_increment_counts_correct::{closure#0} /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:75:35 (integration-79d03ec2d79b6de9+0x24419b) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #9 <integration::race_increment_counts_correct::{closure#0} as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x2464c6) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #10 <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x26e36d) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #11 test::__rust_begin_short_backtrace::<core::result::Result<(), alloc::string::String>, fn() -> core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:663:18 (integration-79d03ec2d79b6de9+0x2490ba) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #12 <test::types::RunnableTest>::run /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:145:40 (integration-79d03ec2d79b6de9+0x31dea9) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #13 test::run_test_in_process::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:74 (integration-79d03ec2d79b6de9+0x251be4) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #14 <core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x333c54) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #15 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x2f75da) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #16 __rust_try test.55d570b6a0338093-cgu.09 (integration-79d03ec2d79b6de9+0x302638) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #17 std::panicking::catch_unwind::<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x2f6c63) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #18 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x3181c8) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #19 test::run_test_in_process /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:27 (integration-79d03ec2d79b6de9+0x253ede) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)     
    #20 test::run_test::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:607:43 (integration-79d03ec2d79b6de9+0x252c5b) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)   
    #21 test::run_test::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:637:41 (integration-79d03ec2d79b6de9+0x25315c) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)   
    #22 std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18 (integration-79d03ec2d79b6de9+0x2665d1) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #23 std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:91:13 (integration-79d03ec2d79b6de9+0x363383) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #24 <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x333be9) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #25 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x2f74ef) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #26 __rust_try test.55d570b6a0338093-cgu.09 (integration-79d03ec2d79b6de9+0x302638) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #27 std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x2f6ec3) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #28 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x318149) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #29 std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26 (integration-79d03ec2d79b6de9+0x362192) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #30 <std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x2679e5) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #31 <alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2206:9 (integration-79d03ec2d79b6de9+0x52b04e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #32 <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17 (integration-79d03ec2d79b6de9+0x4096de) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)

SUMMARY: ThreadSanitizer: data race /mnt/d/_dev/rust/project5_broken_app/src/concurrency.rs:15:21 in broken_app::concurrency::race_increment::{closure#0}
==================
==================
WARNING: ThreadSanitizer: data race (pid=12715)
  Write of size 8 at 0x55a84f5e2f90 by thread T11:
    #0 broken_app::concurrency::race_increment::{closure#0} /mnt/d/_dev/rust/project5_broken_app/src/concurrency.rs:15:21 (integration-79d03ec2d79b6de9+0x3986d0) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #1 std::sys::backtrace::__rust_begin_short_backtrace::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18 (integration-79d03ec2d79b6de9+0x3a1551) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #2 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:91:13 (integration-79d03ec2d79b6de9+0x397cc3) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #3 <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x3a2199) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #4 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x3a1b0f) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #5 __rust_try 5bzzf1mhf3cke90co7zwxqxlz (integration-79d03ec2d79b6de9+0x3a1e98) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #6 std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x3a1783) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #7 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x3a1609) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #8 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26 (integration-79d03ec2d79b6de9+0x3978c2) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #9 <std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x394105) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #10 <alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2206:9 (integration-79d03ec2d79b6de9+0x52b04e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #11 <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17 (integration-79d03ec2d79b6de9+0x4096de) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)

  Previous write of size 8 at 0x55a84f5e2f90 by thread T12:
    #0 broken_app::concurrency::race_increment::{closure#0} /mnt/d/_dev/rust/project5_broken_app/src/concurrency.rs:15:21 (integration-79d03ec2d79b6de9+0x3986d0) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #1 std::sys::backtrace::__rust_begin_short_backtrace::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18 (integration-79d03ec2d79b6de9+0x3a1551) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #2 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:91:13 (integration-79d03ec2d79b6de9+0x397cc3) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #3 <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x3a2199) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #4 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x3a1b0f) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #5 __rust_try 5bzzf1mhf3cke90co7zwxqxlz (integration-79d03ec2d79b6de9+0x3a1e98) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #6 std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x3a1783) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #7 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x3a1609) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #8 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26 (integration-79d03ec2d79b6de9+0x3978c2) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #9 <std::thread::lifecycle::spawn_unchecked<broken_app::concurrency::race_increment::{closure#0}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x394105) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #10 <alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2206:9 (integration-79d03ec2d79b6de9+0x52b04e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #11 <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17 (integration-79d03ec2d79b6de9+0x4096de) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)

  Location is global 'broken_app::concurrency::COUNTER' of size 8 at 0x55a84f5e2f90 (integration-79d03ec2d79b6de9+0x1605f90)

  Thread T11 (tid=12727, running) created by thread T9 at:
    #0 pthread_create /rustc/llvm/src/llvm-project/compiler-rt/lib/tsan/rtl/tsan_interceptors_posix.cpp:1078:3 (integration-79d03ec2d79b6de9+0x1b5b5a) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #1 <std::sys::thread::unix::Thread>::new /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:98:19 (integration-79d03ec2d79b6de9+0x40512e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #2 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:137:26 (integration-79d03ec2d79b6de9+0x397453) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #3 <std::thread::builder::Builder>::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/builder.rs:261:32 (integration-79d03ec2d79b6de9+0x39ba97) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #4 <std::thread::builder::Builder>::spawn::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/builder.rs:191:23 (integration-79d03ec2d79b6de9+0x39bbec) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #5 std::thread::functions::spawn::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:131:20 (integration-79d03ec2d79b6de9+0x39b923) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #6 broken_app::concurrency::race_increment /mnt/d/_dev/rust/project5_broken_app/src/concurrency.rs:12:22 (integration-79d03ec2d79b6de9+0x39aa10) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #7 integration::race_increment_counts_correct /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:80:9 (integration-79d03ec2d79b6de9+0x242bf2) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #8 integration::race_increment_counts_correct::{closure#0} /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:75:35 (integration-79d03ec2d79b6de9+0x24419b) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #9 <integration::race_increment_counts_correct::{closure#0} as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x2464c6) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #10 <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x26e36d) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #11 test::__rust_begin_short_backtrace::<core::result::Result<(), alloc::string::String>, fn() -> core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:663:18 (integration-79d03ec2d79b6de9+0x2490ba) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #12 <test::types::RunnableTest>::run /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:145:40 (integration-79d03ec2d79b6de9+0x31dea9) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #13 test::run_test_in_process::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:74 (integration-79d03ec2d79b6de9+0x251be4) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #14 <core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x333c54) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #15 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x2f75da) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #16 __rust_try test.55d570b6a0338093-cgu.09 (integration-79d03ec2d79b6de9+0x302638) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #17 std::panicking::catch_unwind::<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x2f6c63) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #18 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x3181c8) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #19 test::run_test_in_process /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:27 (integration-79d03ec2d79b6de9+0x253ede) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)     
    #20 test::run_test::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:607:43 (integration-79d03ec2d79b6de9+0x252c5b) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)   
    #21 test::run_test::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:637:41 (integration-79d03ec2d79b6de9+0x25315c) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)   
    #22 std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18 (integration-79d03ec2d79b6de9+0x2665d1) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #23 std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:91:13 (integration-79d03ec2d79b6de9+0x363383) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #24 <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x333be9) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #25 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x2f74ef) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #26 __rust_try test.55d570b6a0338093-cgu.09 (integration-79d03ec2d79b6de9+0x302638) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #27 std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x2f6ec3) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #28 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x318149) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #29 std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26 (integration-79d03ec2d79b6de9+0x362192) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #30 <std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x2679e5) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #31 <alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2206:9 (integration-79d03ec2d79b6de9+0x52b04e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #32 <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17 (integration-79d03ec2d79b6de9+0x4096de) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)

  Thread T12 (tid=12728, running) created by thread T9 at:
    #0 pthread_create /rustc/llvm/src/llvm-project/compiler-rt/lib/tsan/rtl/tsan_interceptors_posix.cpp:1078:3 (integration-79d03ec2d79b6de9+0x1b5b5a) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #1 <std::sys::thread::unix::Thread>::new /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:98:19 (integration-79d03ec2d79b6de9+0x40512e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #2 std::thread::lifecycle::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:137:26 (integration-79d03ec2d79b6de9+0x397453) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #3 <std::thread::builder::Builder>::spawn_unchecked::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/builder.rs:261:32 (integration-79d03ec2d79b6de9+0x39ba97) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #4 <std::thread::builder::Builder>::spawn::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/builder.rs:191:23 (integration-79d03ec2d79b6de9+0x39bbec) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #5 std::thread::functions::spawn::<broken_app::concurrency::race_increment::{closure#0}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/functions.rs:131:20 (integration-79d03ec2d79b6de9+0x39b923) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #6 broken_app::concurrency::race_increment /mnt/d/_dev/rust/project5_broken_app/src/concurrency.rs:12:22 (integration-79d03ec2d79b6de9+0x39aa10) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #7 integration::race_increment_counts_correct /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:80:9 (integration-79d03ec2d79b6de9+0x242bf2) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #8 integration::race_increment_counts_correct::{closure#0} /mnt/d/_dev/rust/project5_broken_app/tests/integration.rs:75:35 (integration-79d03ec2d79b6de9+0x24419b) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #9 <integration::race_increment_counts_correct::{closure#0} as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x2464c6) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #10 <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x26e36d) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #11 test::__rust_begin_short_backtrace::<core::result::Result<(), alloc::string::String>, fn() -> core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:663:18 (integration-79d03ec2d79b6de9+0x2490ba) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #12 <test::types::RunnableTest>::run /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:145:40 (integration-79d03ec2d79b6de9+0x31dea9) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #13 test::run_test_in_process::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:74 (integration-79d03ec2d79b6de9+0x251be4) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #14 <core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x333c54) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #15 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x2f75da) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #16 __rust_try test.55d570b6a0338093-cgu.09 (integration-79d03ec2d79b6de9+0x302638) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #17 std::panicking::catch_unwind::<core::result::Result<(), alloc::string::String>, core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x2f6c63) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #18 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<test::run_test_in_process::{closure#0}>, core::result::Result<(), alloc::string::String>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x3181c8) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #19 test::run_test_in_process /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:686:27 (integration-79d03ec2d79b6de9+0x253ede) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)     
    #20 test::run_test::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:607:43 (integration-79d03ec2d79b6de9+0x252c5b) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)   
    #21 test::run_test::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:637:41 (integration-79d03ec2d79b6de9+0x25315c) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)   
    #22 std::sys::backtrace::__rust_begin_short_backtrace::<test::run_test::{closure#1}, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18 (integration-79d03ec2d79b6de9+0x2665d1) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #23 std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:91:13 (integration-79d03ec2d79b6de9+0x363383) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #24 <core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:274:9 (integration-79d03ec2d79b6de9+0x333be9) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #25 std::panicking::catch_unwind::do_call::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:581:40 (integration-79d03ec2d79b6de9+0x2f74ef) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #26 __rust_try test.55d570b6a0338093-cgu.09 (integration-79d03ec2d79b6de9+0x302638) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #27 std::panicking::catch_unwind::<(), core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:544:19 (integration-79d03ec2d79b6de9+0x2f6ec3) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #28 std::panic::catch_unwind::<core::panic::unwind_safe::AssertUnwindSafe<std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1}::{closure#0}>, ()> /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14 (integration-79d03ec2d79b6de9+0x318149) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #29 std::thread::lifecycle::spawn_unchecked::<test::run_test::{closure#1}, ()>::{closure#1} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:89:26 (integration-79d03ec2d79b6de9+0x362192) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #30 <std::thread::lifecycle::spawn_unchecked<test::run_test::{closure#1}, ()>::{closure#1} as core::ops::function::FnOnce<()>>::call_once::{shim:vtable#0} /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5 (integration-79d03ec2d79b6de9+0x2679e5) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #31 <alloc::boxed::Box<dyn core::ops::function::FnOnce<(), Output = ()> + core::marker::Send> as core::ops::function::FnOnce<()>>::call_once /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2206:9 (integration-79d03ec2d79b6de9+0x52b04e) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)
    #32 <std::sys::thread::unix::Thread>::new::thread_start /home/mponkin/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:118:17 (integration-79d03ec2d79b6de9+0x4096de) (BuildId: e354bf8ecda9e9f473abb597a56038809a242036)

SUMMARY: ThreadSanitizer: data race /mnt/d/_dev/rust/project5_broken_app/src/concurrency.rs:15:21 in broken_app::concurrency::race_increment::{closure#0}
==================
ok
test sums_even_numbers ... ok
test sums_even_numbers_empty ... ok
test sums_even_numbers_start_with_even ... ok
test use_after_free ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.65s

ThreadSanitizer: reported 2 warnings
```

### Исправление

В файле `src/algo.rs` статическая переменная с доступом через unsafe методы заменена на RwLock<u64> без unsafe

### Результат

Все тесты проходят, инструменты для анализа не находят проблем
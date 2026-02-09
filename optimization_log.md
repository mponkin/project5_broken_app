# Оптимизация приложения
## Профилирование
Профилирование приложения проведено с помощью flamegraph. Для теста использовался модифицированный вариант `demo.rs` - увеличено время работы всех функций - без этого график получался пустой. Так же добавлена функция `concurrency::race_increment`.

![Alt text](flamegraph.png)

На графике можно увидеть:
- в функции `slow_dedup` значительную часть времени занимает сортировка после каждой операции, а так же итерирование с постоянным сравнением
- в функции `slow_fib` высокий тонкий пик - рекурсивные вызовы. Каждый уровень - это вызов следующей степени вложенности, таким образом, в идеале надо избавиться от рекурсии.
- в функции `sum_even` виден столбик обращений внутри цикла - возможно его можно оптимизировать
- справа от `main` видна многопоточная работа `race_increment` - там много ожиданий (используется RwLock)

## Бенчмарки до оптимизации

```
sum_even                time:   [12.281 µs 12.345 µs 12.419 µs]
Found 11 outliers among 100 measurements (11.00%)
  9 (9.00%) high mild
  2 (2.00%) high severe

slow_fib                time:   [5.7526 ms 5.7975 ms 5.8521 ms]
Found 4 outliers among 100 measurements (4.00%)
  3 (3.00%) high mild
  1 (1.00%) high severe

slow_dedup              time:   [8.9362 ms 8.9797 ms 9.0437 ms]
Found 10 outliers among 100 measurements (10.00%)
  5 (5.00%) high mild
  5 (5.00%) high severe

race_increment          time:   [23.741 ms 23.811 ms 23.884 ms]
Found 4 outliers among 100 measurements (4.00%)
  1 (1.00%) low mild
  2 (2.00%) high mild
  1 (1.00%) high severe
```

Подробный отчет доступен в папке [artifacts/criterion_before](./artifacts/criterion_before/report/index.html)

## Оптимизация

- в функции `slow_dedup` полностью изменен алгоритм - значения собираются в HashSet, а затем в вектор, в котором и сортируются перед возвращением результата
- в функции `slow_fib` рекурсивная реализация заменена на цикл
- в функции `sum_even` изменен метод доступа к элементам массива, хотя общая сложность алгоритма не изменилась
- в функции `race_increment` RwLock<u64> заменен на AtomicU64

## Бенчмарки после оптимизации

```
sum_even                time:   [12.346 µs 12.411 µs 12.495 µs]
                        change: [-3.067% +0.379% +3.392%] (p = 0.00 < 0.05)
                        No change in performance detected.
Found 11 outliers among 100 measurements (11.00%)
  4 (4.00%) high mild
  7 (7.00%) high severe

slow_fib                time:   [22.084 ns 22.159 ns 22.233 ns]
                        change: [-100.000% -100.000% -100.000%] (p = 0.00 < 0.05)
                        Performance has improved.
Found 4 outliers among 100 measurements (4.00%)
  2 (2.00%) low mild
  1 (1.00%) high mild
  1 (1.00%) high severe

slow_dedup              time:   [155.00 µs 155.63 µs 156.32 µs]
                        change: [-98.289% -98.275% -98.263%] (p = 0.00 < 0.05)
                        Performance has improved.
Found 8 outliers among 100 measurements (8.00%)
  6 (6.00%) high mild
  2 (2.00%) high severe

race_increment          time:   [4.2981 ms 4.3101 ms 4.3229 ms]ы
                        change: [-81.971% -81.899% -81.825%] (p = 0.00 < 0.05)
                        Performance has improved.
Found 2 outliers among 100 measurements (2.00%)
  1 (1.00%) high mild
  1 (1.00%) high severe
```

Подробный отчет доступен в папке [artifacts/criterion_after](./artifacts/criterion_after/report/index.html)

## Итоги

Запущены все тесты (cargo test, Miri, Valgrind, ASan, TSan) - проблем не выявлено.

- Для функций `slow_dedup` и `slow_fib` изменение алгоритма с упрощением алгоритмической сложности дало самое значительное улучшение, близкое к 100% 
- Для функци `race_increment` замена RwLock<u64> на AtomicU64 дала улучшение более чем на 80% из-за отсутствия ожидания на блокировках
- Для функции `sum_even` изменение доступа к содержимому массива заметных изменений не дало
use std::sync::RwLock;
use std::thread;
use std::time::Duration;

static COUNTER: RwLock<u64> = RwLock::new(0);

pub fn race_increment(iterations: usize, threads: usize) -> u64 {
    reset_counter();
    let mut handles = Vec::new();
    for _ in 0..threads {
        handles.push(thread::spawn(move || {
            for _ in 0..iterations {
                *COUNTER.write().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        let _ = h.join();
    }
    *COUNTER.read().unwrap()
}

pub fn read_after_sleep() -> u64 {
    thread::sleep(Duration::from_millis(10));
    *COUNTER.read().unwrap()
}

/// Сброс счётчика
pub fn reset_counter() {
    *COUNTER.write().unwrap() = 0;
}

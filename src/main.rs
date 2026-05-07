use std::time::Instant;
use std::thread;
use std::time::Duration;

use threadpool_rust::ThreadPool;

fn cpu_task(task_id: usize) {
    println!(
        "Task {} started on thread {:?}",
        task_id,
        thread::current().id()
    );

    let mut sum = 0u64;

    for i in 0..100_000_000 {
        sum = sum.wrapping_add(i);
    }

    println!(
        "Task {} finished on thread {:?}, sum={}",
        task_id,
        thread::current().id(),
        sum
    );
}

fn io_task() {
    thread::sleep(Duration::from_millis(50));
}

fn main() {
    let n = 12;

    // -----------------------------
    // Single-thread benchmark
    // -----------------------------
    println!("Running single-thread benchmark...");

    let start = Instant::now();

    for i in 0..n {
        cpu_task(i);
    }

    println!(
        "Single-thread time: {:?}",
        start.elapsed()
    );

    // -----------------------------
    // Thread pool benchmark
    // -----------------------------
    println!("\nRunning thread-pool benchmark...");

    let pool = ThreadPool::new(4);

    let start = Instant::now();

    for i in 0..n {
        pool.execute(move || {
            cpu_task(i);
        });
    }

    drop(pool);

    println!(
        "Thread-pool time: {:?}",
        start.elapsed()
    );
}
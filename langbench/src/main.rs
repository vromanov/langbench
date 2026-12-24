//! Times work that the language itself does, with no files and no window.
//!
//! langbench TASK [SIZE] prints a number that depends on the result, and the time of the work alone.
//! Only `matrix` takes a size.

use kernels::Numbers;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

const THREADS: u64 = 16;
const STEPS: u64 = 400_000;

fn report(check: u64, start: Instant) {
    print(check, start.elapsed().as_micros());
}

fn print(check: u64, time: u128) {
    println!("check {check}");
    println!("work_us {time}");
}

fn hash() {
    let mut numbers = Numbers::new();
    let words: Vec<u64> = (0..4 << 20).map(|_| numbers.next()).collect();
    let start = Instant::now();
    let mut check: u64 = 0;
    for _ in 0..8 {
        check ^= kernels::hash(&words).rotate_left((check % 64) as u32);
    }
    report(check, start);
}

fn collatz() {
    let start = Instant::now();
    report(kernels::collatz(2_000_000), start);
}

fn sort() {
    let mut numbers = Numbers::new();
    let mut items: Vec<u32> = (0..10_000_000).map(|_| (numbers.next() >> 32) as u32).collect();
    let start = Instant::now();
    kernels::sort(&mut items);
    let time = start.elapsed().as_micros();
    for i in 1..items.len() {
        if items[i] < items[i - 1] {
            panic!("the items are not sorted");
        }
    }
    let mut check: u64 = 0;
    for i in (0..items.len()).step_by(9973) {
        check = check.wrapping_mul(31).wrapping_add(items[i] as u64);
    }
    print(check, time);
}

fn table() {
    let mut numbers = Numbers::new();
    let keys: Vec<u64> = (0..5_000_000).map(|_| numbers.next()).collect();
    let start = Instant::now();
    report(kernels::table(&keys, 23), start);
}

fn trees() {
    let start = Instant::now();
    report(kernels::trees(20, 6), start);
}

fn matrix(size: usize) {
    let mut numbers = Numbers::new();
    let a: Vec<f64> = (0..size * size).map(|_| (numbers.next() % 100) as f64).collect();
    let b: Vec<f64> = (0..size * size).map(|_| (numbers.next() % 100) as f64).collect();
    let start = Instant::now();
    let product = kernels::multiply(&a, &b, size);
    let mut check: u64 = 0;
    for value in &product {
        check = check.wrapping_mul(31).wrapping_add(*value as u64);
    }
    report(check, start);
}

/// Threads that wait for each other. This one tests the standard library and the system, too.
fn locks() {
    let start = Instant::now();
    let counter = Arc::new(Mutex::new(0u64));
    let mut workers = Vec::new();
    for _ in 0..THREADS {
        let counter = counter.clone();
        workers.push(std::thread::spawn(move || {
            for _ in 0..STEPS {
                *counter.lock().unwrap() += 1;
            }
        }));
    }
    for worker in workers {
        worker.join().unwrap();
    }
    let total = *counter.lock().unwrap();
    report(total, start);
}

fn main() {
    let task = std::env::args().nth(1).unwrap_or(String::new());
    let size = std::env::args().nth(2).and_then(|word| word.parse::<usize>().ok());
    match task.as_str() {
        "hash" => hash(),
        "collatz" => collatz(),
        "sort" => sort(),
        "table" => table(),
        "trees" => trees(),
        "matrix" => matrix(size.unwrap_or(768)),
        "locks" => locks(),
        _ => println!("usage: langbench hash|collatz|sort|table|trees|matrix|locks"),
    }
}

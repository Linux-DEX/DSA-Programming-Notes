// atomics_and_ordering.rs
// Atomics and memory ordering.

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(AtomicI32::new(0));
    let mut handles = vec![];
    for _ in 0..4 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                c.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for h in handles { h.join().unwrap(); }
    println!("counter = {}", counter.load(Ordering::SeqCst));

    // Ordering: Relaxed, Acquire, Release, AcqRel, SeqCst.
    // Acquire/Release pairs synchronize memory between threads.
    let flag = AtomicBool::new(false);
    flag.store(true, Ordering::Release);
    // another thread: if flag.load(Ordering::Acquire) { ... sees writes ... }

    // Fences.
    std::sync::atomic::fence(Ordering::SeqCst);

    // AtomicPtr for lock-free structures.
    println!("atomics enable lock-free concurrency.");
}

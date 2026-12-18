// concurrency.rs
// Concurrency: threads, channels, Mutex, Arc.

use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    // Spawning a thread.
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("thread: {}", i);
            thread::sleep(Duration::from_millis(10));
        }
    });
    for i in 1..=3 {
        println!("main: {}", i);
        thread::sleep(Duration::from_millis(10));
    }
    handle.join().unwrap();

    // Message passing with channels.
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let vals = vec!["hi", "from", "thread"];
        for v in vals { tx.send(v).unwrap(); thread::sleep(Duration::from_millis(10)); }
    });
    for received in rx { println!("got: {}", received); }

    // Shared state with Mutex + Arc.
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut n = c.lock().unwrap();
            *n += 1;
        }));
    }
    for h in handles { h.join().unwrap(); }
    println!("counter = {}", *counter.lock().unwrap());

    // scoped threads (Rust 1.63+): borrow local data safely.
    let mut data = vec![1, 2, 3];
    thread::scope(|s| {
        s.spawn(|| { println!("scoped: {:?}", data); });
    });
    data.push(4);
    println!("data: {:?}", data);
}

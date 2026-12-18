// send_and_sync.rs
// Send and Sync marker traits: thread safety.

use std::sync::{Arc, Mutex};
use std::thread;

// A type is Send if it can move between threads; Sync if &T is Send.
fn main() {
    // i32, String, Vec are Send + Sync.
    // Rc is !Send and !Sync (use Arc instead).
    // RefCell is !Sync (use Mutex instead).

    let data = Arc::new(Mutex::new(vec![1, 2, 3]));
    let mut handles = vec![];
    for i in 0..3 {
        let d = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            let mut v = d.lock().unwrap();
            v.push(i);
        }));
    }
    for h in handles { h.join().unwrap(); }
    println!("{:?}", *data.lock().unwrap());

    // PhantomData can adjust Send/Sync: PhantomData<*const T> makes !Send+!Sync.
    println!("Send/Sync are auto traits; opt out with PhantomData.");
}

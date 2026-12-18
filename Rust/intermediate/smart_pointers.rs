// smart_pointers.rs
// Smart pointers: Box, Rc, RefCell, Arc, Weak.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

fn main() {
    // Box: heap allocation, single owner.
    let b = Box::new(5);
    println!("boxed: {}", b);

    // Recursive type needs Box.
    #[derive(Debug)]
    enum List {
        Cons(i32, Box<List>),
        Nil,
    }
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    println!("{:?}", list);

    // Rc: reference counted, shared ownership (single thread).
    let a = Rc::new(String::from("shared"));
    let b = Rc::clone(&a);
    println!("rc count = {}", Rc::strong_count(&a));
    println!("{} {}", a, b);

    // RefCell: interior mutability, runtime borrow checks.
    let data = RefCell::new(5);
    *data.borrow_mut() += 1;
    println!("refcell: {}", data.borrow());

    // Arc + Mutex: shared mutable state across threads.
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..4 {
        let c = Arc::clone(&counter);
        handles.push(std::thread::spawn(move || {
            let mut n = c.lock().unwrap();
            *n += 1;
        }));
    }
    for h in handles { h.join().unwrap(); }
    println!("counter = {}", *counter.lock().unwrap());
}

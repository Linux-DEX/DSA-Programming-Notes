// interior_mutability.rs
// Interior mutability: Cell, RefCell, Mutex, RwLock.

use std::cell::{Cell, RefCell};
use std::sync::{Mutex, RwLock};

fn main() {
    // Cell: Copy types, set/get without &mut.
    let c = Cell::new(5);
    c.set(10);
    println!("cell: {}", c.get());

    // RefCell: runtime borrow checks for non-Copy types.
    let r = RefCell::new(vec![1, 2]);
    r.borrow_mut().push(3);
    println!("refcell: {:?}", r.borrow());

    // Mutex: blocking lock for threads.
    let m = Mutex::new(0);
    {
        let mut g = m.lock().unwrap();
        *g += 1;
    }
    println!("mutex: {}", *m.lock().unwrap());

    // RwLock: multiple readers or one writer.
    let rw = RwLock::new(5);
    {
        let r = rw.read().unwrap();
        println!("read: {}", *r);
    }
    {
        let mut w = rw.write().unwrap();
        *w += 1;
    }
    println!("rwlock: {}", *rw.read().unwrap());
}

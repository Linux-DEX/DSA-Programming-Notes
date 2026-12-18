// pin_and_unpin.rs
// Pin and Unpin: pinning values in memory (needed for self-referential futures).

use std::pin::Pin;
use std::marker::PhantomPinned;

// A type that must not move once pinned.
struct NotMovable {
    data: String,
    _pin: PhantomPinned,
}

fn main() {
    // Pinning on the heap.
    let mut pinned = Box::pin(NotMovable { data: "hi".into(), _pin: PhantomPinned });
    // Safe access to fields via Pin::as_mut / get_mut (only if Unpin).
    // NotMovable is !Unpin, so we must use unsafe or projection.
    unsafe {
        let r = pinned.as_mut().get_unchecked_mut();
        r.data.push_str("!");
    }
    println!("{}", pinned.data);

    // Pin<&mut T> prevents moving T; Unpin types can be unpinned freely.
    let mut x = 5;
    let mut p = Pin::new(&mut x);
    *p = 10; // i32 is Unpin, so deref mut allowed
    println!("{}", x);
}

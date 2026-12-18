// type_state_pattern.rs
// Typestate pattern: encode state in types to prevent invalid calls.

use std::marker::PhantomData;

struct Locked;
struct Unlocked;

struct Door<State> {
    _state: PhantomData<State>,
}

impl Door<Locked> {
    fn new() -> Self { Door { _state: PhantomData } }
    fn unlock(self) -> Door<Unlocked> { Door { _state: PhantomData } }
}

impl Door<Unlocked> {
    fn lock(self) -> Door<Locked> { Door { _state: PhantomData } }
    fn open(&self) { println!("door opened"); }
}

fn main() {
    let d = Door::<Locked>::new();
    // d.open(); // ERROR: method not found on Door<Locked>
    let d = d.unlock();
    d.open();
    let _ = d.lock();
    println!("typestate prevents invalid operations at compile time.");
}

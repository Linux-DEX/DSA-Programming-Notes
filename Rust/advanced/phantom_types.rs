// phantom_types.rs
// Phantom types: type-level markers with no runtime cost.

use std::marker::PhantomData;

// Units via phantom type.
struct Meters;
struct Seconds;

struct Quantity<U> {
    value: f64,
    _unit: PhantomData<U>,
}

impl<U> Quantity<U> {
    fn new(v: f64) -> Self { Self { value: v, _unit: PhantomData } }
}

fn add_same<U>(a: Quantity<U>, b: Quantity<U>) -> Quantity<U> {
    Quantity::new(a.value + b.value)
}

fn main() {
    let m1 = Quantity::<Meters>::new(10.0);
    let m2 = Quantity::<Meters>::new(5.0);
    let m3 = add_same(m1, m2);
    println!("meters: {}", m3.value);

    // let bad = add_same(Quantity::<Meters>::new(1.0), Quantity::<Seconds>::new(2.0));
    // ERROR: mismatched types
    println!("phantom types enforce compile-time units.");
}

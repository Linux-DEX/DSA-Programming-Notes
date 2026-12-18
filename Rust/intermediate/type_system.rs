// type_system.rs
// Type system: newtype, type aliases, PhantomData preview.

// Type alias.
type Kilometers = i32;

// Newtype: wrap a primitive for type safety.
struct Meters(i32);
struct Seconds(i32);

impl Meters {
    fn value(&self) -> i32 { self.0 }
}

fn speed(m: Meters, s: Seconds) -> f64 {
    m.value() as f64 / s.0 as f64
}

fn main() {
    let d: Kilometers = 5;
    println!("km: {}", d);

    let m = Meters(100);
    let s = Seconds(10);
    println!("speed: {}", speed(m, s));

    // Never type (!) appears in diverging functions.
    fn never_returns() -> ! { panic!("never"); }
    let _ = never_returns; // not called

    // PhantomData is in advanced/phantom_types.rs
    println!("newtype prevents mixing Meters and Seconds.");
}

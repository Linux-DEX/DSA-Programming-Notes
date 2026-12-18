// traits_advanced.rs
// Advanced traits: trait objects, dyn, associated types, default methods.

trait Draw {
    fn draw(&self);
    fn area(&self) -> f64 { 0.0 } // default method
}

struct Circle { r: f64 }
struct Square { side: f64 }

impl Draw for Circle {
    fn draw(&self) { println!("circle r={}", self.r); }
    fn area(&self) -> f64 { std::f64::consts::PI * self.r * self.r }
}
impl Draw for Square {
    fn draw(&self) { println!("square side={}", self.side); }
    fn area(&self) -> f64 { self.side * self.side }
}

// Trait object: dynamic dispatch via dyn.
fn draw_all(shapes: &[Box<dyn Draw>]) {
    for s in shapes { s.draw(); println!("  area={}", s.area()); }
}

// Associated type.
trait Iterator2 {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

struct Counter { n: u32 }
impl Iterator2 for Counter {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.n += 1;
        if self.n <= 3 { Some(self.n) } else { None }
    }
}

fn main() {
    let shapes: Vec<Box<dyn Draw>> = vec![Box::new(Circle { r: 2.0 }), Box::new(Square { side: 3.0 })];
    draw_all(&shapes);

    // Static dispatch (generics) vs dynamic (dyn): monomorphization vs vtable.
    let mut c = Counter { n: 0 };
    while let Some(v) = c.next() { print!("{} ", v); }
    println!();
}

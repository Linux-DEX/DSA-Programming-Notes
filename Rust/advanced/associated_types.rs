// associated_types.rs
// Associated types in traits: cleaner than generic type params in many cases.

trait Container {
    type Item;
    fn get(&self, idx: usize) -> Option<&Self::Item>;
    fn len(&self) -> usize;
}

struct IntVec(Vec<i32>);
impl Container for IntVec {
    type Item = i32;
    fn get(&self, idx: usize) -> Option<&i32> { self.0.get(idx) }
    fn len(&self) -> usize { self.0.len() }
}

// Generic alternative (less ergonomic): trait Container<T> { ... }
// Associated types avoid specifying T at every use site.

fn print_first<C: Container>(c: &C) where C::Item: std::fmt::Debug {
    if let Some(v) = c.get(0) { println!("first: {:?}", v); }
}

fn main() {
    let c = IntVec(vec![10, 20, 30]);
    print_first(&c);
    println!("len: {}", c.len());
}

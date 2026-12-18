// trait_objects_and_dyn.rs
// Trait objects and dyn: vtables, object safety.

trait Animal {
    fn speak(&self);
    // Object-safe: no generic methods, no Self in return by value (usually).
}

struct Dog;
struct Cat;
impl Animal for Dog { fn speak(&self) { println!("woof"); } }
impl Animal for Cat { fn speak(&self) { println!("meow"); } }

// Non-object-safe trait (generic method):
trait NotObjectSafe {
    fn foo<T>(&self, x: T);
}

fn make_noise(a: &dyn Animal) { a.speak(); }

fn main() {
    let animals: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)];
    for a in &animals { make_noise(a.as_ref()); }

    // Size of trait object fat pointer: data + vtable.
    println!("dyn Animal is a fat pointer (ptr + vtable).");

    // Object safety rules: methods cannot be generic, cannot use Self by value,
    // cannot have associated functions without self.
}

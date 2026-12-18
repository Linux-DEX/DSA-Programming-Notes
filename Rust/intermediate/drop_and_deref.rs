// drop_and_deref.rs
// Drop and Deref traits: custom cleanup and deref coercion.

use std::ops::Deref;

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> { MyBox(x) }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl<T> Drop for MyBox<T> {
    fn drop(&mut self) { println!("dropping MyBox"); }
}

fn hello(name: &str) { println!("hello {}", name); }

struct Custom {
    name: String,
}
impl Drop for Custom {
    fn drop(&mut self) { println!("Custom {} dropped", self.name); }
}

fn main() {
    let x = MyBox::new(5);
    println!("{}", *x); // deref
    // Deref coercion: MyBox<String> -> &str automatically.
    let mb = MyBox::new(String::from("rust"));
    hello(&mb);

    {
        let c = Custom { name: String::from("tmp") };
        println!("{}", c.name);
    } // dropped here
    println!("end");
}

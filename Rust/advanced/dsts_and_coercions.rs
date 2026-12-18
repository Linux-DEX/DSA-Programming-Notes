// dsts_and_coercions.rs
// DSTs, ?Sized, coercions, method resolution, UFCS.

use std::fmt::Display;

// ?Sized: allow dynamically sized types.
fn print_it<T: ?Sized + Display>(x: &T) {
    println!("{}", x);
}

fn main() {
    // Deref coercion: &String -> &str, &Vec<T> -> &[T].
    let s = String::from("hi");
    print_it(&s); // &String coerces to &str

    // Unsizing coercion: [i32; 3] -> [i32], Box<[i32;3]> -> Box<[i32]>.
    let arr: [i32; 3] = [1, 2, 3];
    let slice: &[i32] = &arr;
    println!("{:?}", slice);

    // UFCS: universal function call syntax.
    let x = <i32 as Default>::default();
    println!("{}", x);

    // Method resolution: auto-ref, auto-deref.
    let v = vec![1, 2, 3];
    println!("{}", v.len()); // &Vec -> &[i32] via deref

    // DSTs: str, [T], dyn Trait are !Sized; must be behind a pointer.
    let r: &dyn Display = &42;
    println!("{}", r);
}

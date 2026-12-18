// ownership.rs
// Ownership: each value has one owner; scope-based drop.

fn main() {
    // s is the owner of the String.
    let s = String::from("hello");
    println!("{}", s);

    // Move: ownership transfers to s2; s is no longer valid.
    let s2 = s;
    println!("{}", s2);
    // println!("{}", s); // ERROR: value borrowed after move

    // Clone: deep copy.
    let a = String::from("world");
    let b = a.clone();
    println!("a = {}, b = {}", a, b);

    // Copy types (integers, bool, char, tuples of Copy types) are copied, not moved.
    let x = 5;
    let y = x;
    println!("x = {}, y = {}", x, y);

    // Scope: value dropped at end of scope.
    {
        let t = String::from("temp");
        println!("{}", t);
    } // t dropped here
    // println!("{}", t); // ERROR
}

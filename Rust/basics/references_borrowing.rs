// references_borrowing.rs
// Borrowing values with references without taking ownership.

fn main() {
    let s = String::from("hello");

    // Immutable borrow: can have many.
    let len = calculate_length(&s);
    println!("'{}' has length {}", s, len); // s still valid

    // Mutable borrow: only one at a time, and no immutable borrows alongside.
    let mut s2 = String::from("hi");
    change(&mut s2);
    println!("{}", s2);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change(s: &mut String) {
    s.push_str(", world");
}

// Rules:
// 1. At any time, either one mutable reference OR any number of immutable refs.
// 2. References must always be valid (no dangling).

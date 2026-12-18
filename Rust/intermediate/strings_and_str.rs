// strings_and_str.rs
// Strings: String vs &str, UTF-8, slicing.

fn main() {
    // &str: string slice (borrowed, immutable view).
    let s: &str = "hello";
    // String: owned, heap-allocated, growable.
    let mut owned = String::from("hello");
    owned.push_str(" world");
    owned.push('!');
    println!("{}", owned);

    // Concatenation.
    let a = String::from("foo");
    let b = String::from("bar");
    let c = a + &b; // a moved
    println!("{}", c);
    // println!("{}", a); // ERROR: moved

    // format! builds a String without moving.
    let x = String::from("hi");
    let y = format!("{} {}", x, "there");
    println!("{} {}", x, y);

    // UTF-8: indexing by byte, not char.
    let emoji = "🦀Rust";
    println!("bytes: {}", emoji.len());
    println!("chars: {}", emoji.chars().count());
    for ch in emoji.chars() { print!("{} ", ch); }
    println!();

    // Slicing must be on char boundaries.
    let slice = &emoji[4..]; // start after the 4-byte crab
    println!("slice: {}", slice);
}

// slices.rs
// Slices: a view into a contiguous sequence.

fn main() {
    let s = String::from("hello world");

    // String slice (&str) is a view into part of a String.
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("{} {}", hello, world);

    // Shorthand
    let whole = &s[..];
    println!("{}", whole);

    // Array slice
    let arr = [1, 2, 3, 4, 5];
    let slice = &arr[1..3]; // [2, 3]
    println!("{:?}", slice);

    // A function taking a string slice works with both &String and &str.
    let word = first_word(&s);
    println!("first word: {}", word);
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    &s[..]
}

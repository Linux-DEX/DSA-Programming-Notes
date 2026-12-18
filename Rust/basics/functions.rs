// functions.rs
// Defining and calling functions, parameters, return values.

// A function with parameters and a return value.
fn add(a: i32, b: i32) -> i32 {
    a + b // last expression is the return value (no semicolon)
}

// Function returning nothing (unit type ()).
fn greet(name: &str) {
    println!("Hello, {}!", name);
}

// Early return with `return`.
fn max_of(a: i32, b: i32) -> i32 {
    if a > b {
        return a;
    }
    b
}

fn main() {
    greet("Rust");
    println!("add(2,3) = {}", add(2, 3));
    println!("max(7,4) = {}", max_of(7, 4));
}

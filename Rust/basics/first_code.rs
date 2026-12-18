// first_code.rs
// The smallest Rust program: a main function that prints text.

// `fn` declares a function. `main` is the entry point of every executable.
fn main() {
    // println! is a macro (note the `!`) that prints a line.
    println!("Hello, Rust!");

    // Format values with {} placeholders.
    let name = "Buffy";
    let year = 2026;
    println!("Welcome {}, year {}", name, year);
}

// Run with: cargo run   (if inside a Cargo project)
// or: rustc first_code.rs && ./first_code

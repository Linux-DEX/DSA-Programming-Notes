// variables.rs
// Variables, mutability, shadowing, and constants.

fn main() {
    // By default variables are immutable.
    let x = 5;
    println!("x = {}", x);

    // Use `mut` to make a variable mutable.
    let mut y = 10;
    y = y + 1;
    println!("y = {}", y);

    // Shadowing: declare a new variable with the same name.
    let z = 5;
    let z = z * 2; // z is now 10
    let z = "ten"; // type can change
    println!("z = {}", z);

    // Constants: always immutable, type must be annotated, SCREAMING_SNAKE_CASE.
    const MAX_POINTS: u32 = 100_000;
    println!("MAX_POINTS = {}", MAX_POINTS);
}

// Challenge idea: swap two numbers without a temp variable.

// documentation.rs
// Documentation: doc comments, rustdoc, doc tests.

/// Adds two numbers.
///
/// # Examples
///
/// ```
/// use documentation::add; // (module path in a crate)
/// assert_eq!(add(2, 3), 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// A point in 2D space.
#[derive(Debug)]
pub struct Point {
    /// x coordinate
    pub x: i32,
    /// y coordinate
    pub y: i32,
}

fn main() {
    println!("{}", add(1, 2));
    // Run `cargo doc --open` to build docs.
    // Doc tests run with `cargo test` (the ``` blocks above).
    // Module-level docs: //! at top of file.
    println!("docs live next to code via /// and //!.");
}

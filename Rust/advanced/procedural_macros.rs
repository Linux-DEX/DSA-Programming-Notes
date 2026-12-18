// procedural_macros.rs
// Procedural macros: derive, attribute, function-like.

// Procedural macros live in a separate crate with:
// [lib]
// proc-macro = true
// dependencies: syn, quote, proc-macro2

// Example derive macro usage (the macro itself is defined elsewhere):
#[derive(Debug, Clone, PartialEq)]
struct Point { x: i32, y: i32 }

// Attribute macro example (conceptual):
// #[route(GET, "/")]
// fn index() {}

// Function-like macro example (conceptual):
// sql!(SELECT * FROM users)

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{:?}", p.clone());
    println!("proc macros transform token streams at compile time.");
}

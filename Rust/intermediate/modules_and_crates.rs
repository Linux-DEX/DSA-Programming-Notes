// modules_and_crates.rs
// Modules and crates: mod, pub, use, cargo, workspaces.

// Inline module.
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
    fn secret() {} // private
    pub mod inner {
        pub fn mul(a: i32, b: i32) -> i32 { a * b }
    }
}

// Re-export.
use math::inner::mul;

fn main() {
    println!("{}", math::add(2, 3));
    println!("{}", mul(4, 5));
    // math::secret(); // ERROR: private

    // Cargo: `cargo new`, `cargo build`, `cargo run`, `cargo test`.
    // Dependencies in Cargo.toml: [dependencies] serde = "1".
    // Workspaces: [workspace] members = ["crate_a", "crate_b"].
    // Crates: binary (main.rs) vs library (lib.rs).
    println!("modules control visibility; crates are compilation units.");
}

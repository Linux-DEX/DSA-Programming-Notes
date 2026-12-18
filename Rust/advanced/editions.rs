// editions.rs
// Editions: 2015, 2018, 2021, 2024 and migration.

fn main() {
    // Edition is set in Cargo.toml: edition = "2021"
    // Or for a single file: rustc --edition 2021 file.rs

    // Key changes:
    // 2018: module system (crate::, self::, super::), NLL, dyn Trait
    // 2021: disjoint capture in closures, panic! takes format args, prelude additions
    // 2024: gen blocks, let chains improvements, never type, unsafe extern blocks, RPIT capture

    // Migrate: cargo fix --edition
    // Editions are opt-in per crate; crates can mix editions.

    // Rust version vs edition: edition is language syntax; version is compiler.
    println!("editions let Rust evolve without breaking old code.");
}

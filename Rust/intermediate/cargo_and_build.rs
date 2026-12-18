// cargo_and_build.rs
// Cargo and build: workspaces, features, build scripts, profiles, publishing.

fn main() {
    // Cargo.toml basics:
    // [package] name, version, edition = "2021"
    // [dependencies] foo = "1.0", bar = { version = "2", features = ["x"] }
    // [dev-dependencies] for tests/examples
    // [build-dependencies] for build.rs

    // Features: optional deps.
    // [features] default = ["std"]; std = []; full = ["std", "extra"]

    // Workspaces: [workspace] members = ["crate_a", "crate_b"]

    // Build script: build.rs runs before compile; use for codegen/links.

    // Profiles:
    // [profile.release] opt-level = 3, lto = true, codegen-units = 1

    // Commands: cargo build, run, test, doc, clippy, fmt, bench, publish
    // Publishing: cargo login <token>; cargo publish; cargo yank --vers x.y.z

    println!("Cargo is the build system and package manager.");
}

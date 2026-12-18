// embedded_and_wasm.rs
// Embedded and WebAssembly targets.

fn main() {
    // Embedded: #![no_std], HAL crates, cortex-m-rt.
    // Target: thumbv7em-none-eabihf
    // Build: cargo build --target thumbv7em-none-eabihf

    // WebAssembly: target wasm32-unknown-unknown.
    // Build: cargo build --target wasm32-unknown-unknown
    // Use wasm-bindgen for JS interop.

    println!("embedded: no OS, no std, direct hardware.");
    println!("wasm: runs in browser or node.");
    // Both require #![no_std] (often) and special runtimes.
}

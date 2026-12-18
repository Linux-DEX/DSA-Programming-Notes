// no_std.rs
// #![no_std]: Rust without the standard library (embedded, kernels).

// #![no_std]
// #![no_main]
// use core::fmt::Write;
// #[panic_handler]
// fn panic(_info: &core::panic::PanicInfo) -> ! { loop {} }

fn main() {
    // In no_std, only core (and alloc if heap available) is usable.
    // No println!, no Vec (unless alloc), no threads.
    println!("no_std targets: embedded, OS kernels, wasm.");
    println!("Use core:: for primitives; alloc:: for heap types.");
    // Alloc crate: extern crate alloc; use alloc::vec::Vec;
}

// ffi_advanced.rs
// FFI: calling C from Rust and exposing Rust to C.

// Declare external C functions.
extern "C" {
    fn abs(input: i32) -> i32;
    fn strlen(s: *const u8) -> usize;
}

// Expose a Rust function to C.
#[no_mangle]
pub extern "C" fn add(a: i32, b: i32) -> i32 { a + b }

fn main() {
    unsafe {
        println!("abs(-5) = {}", abs(-5));
        let s = b"hello\0";
        println!("strlen = {}", strlen(s.as_ptr()));
    }
    println!("add(2,3) = {}", add(2, 3));
    // Use bindgen to generate bindings; cbindgen for the reverse.
}

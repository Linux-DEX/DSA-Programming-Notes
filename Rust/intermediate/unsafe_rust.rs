// unsafe_rust.rs
// Unsafe Rust: unsafe blocks, raw pointers, unsafe functions.

fn main() {
    // Raw pointers.
    let mut x = 5;
    let r1 = &x as *const i32;
    let r2 = &mut x as *mut i32;

    unsafe {
        println!("r1 = {}", *r1);
        *r2 = 10;
        println!("r2 = {}", *r2);
    }
    println!("x = {}", x);

    // Unsafe function.
    unsafe fn dangerous() { println!("dangerous called"); }
    unsafe { dangerous(); }

    // Unsafe trait.
    unsafe trait Foo { fn bar(&self); }
    struct S;
    unsafe impl Foo for S {
        fn bar(&self) { println!("bar"); }
    }
    let s = S;
    s.bar();

    // FFI: calling C (declaration only; needs a linked lib to run).
    // extern "C" { fn abs(input: i32) -> i32; }
    // unsafe { println!("{}", abs(-5)); }
    println!("ffi: declare extern \"C\" blocks, call inside unsafe.");
}

// const_functions.rs
// Const functions and const eval: compute at compile time.

const fn factorial(n: u64) -> u64 {
    let mut r = 1;
    let mut i = 2;
    while i <= n {
        r *= i;
        i += 1;
    }
    r
}

const FACT_5: u64 = factorial(5);

struct Foo {
    data: [u8; 4],
}
impl Foo {
    const fn new() -> Self {
        Self { data: [1, 2, 3, 4] }
    }
}

fn main() {
    println!("5! = {}", FACT_5);
    let f = Foo::new();
    println!("{:?}", f.data);

    // const blocks (Rust 1.79+): const { ... }
    let x = const { factorial(6) };
    println!("6! = {}", x);

    // Const generics often pair with const fn.
    println!("const fn runs at compile time when possible.");
}

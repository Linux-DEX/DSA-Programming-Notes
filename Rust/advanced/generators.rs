// generators.rs
// Generators / coroutines: gen blocks and yield.

fn main() {
    // gen blocks (stabilized in recent editions as `gen fn`/`gen` blocks).
    // Example (requires recent compiler):
    // let g = gen {
    //     yield 1;
    //     yield 2;
    //     yield 3;
    // };
    // for v in g { println!("{}", v); }

    // Generator trait (core::ops::Generator) is the underlying mechanism.
    // Async is built on generators/coroutines.

    // Until stable on your toolchain, use iterators:
    let v: Vec<i32> = (1..=3).collect();
    for x in v { print!("{} ", x); }
    println!();

    println!("gen blocks produce lazy sequences via yield.");
}

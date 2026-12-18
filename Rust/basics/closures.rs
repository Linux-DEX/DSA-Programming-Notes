// closures.rs
// Closures: anonymous functions that capture their environment.

fn main() {
    let add_one = |x: i32| x + 1;
    println!("add_one(5) = {}", add_one(5));

    // Capturing environment
    let y = 10;
    let add_y = |x| x + y;
    println!("add_y(5) = {}", add_y(5));

    // Mutable capture
    let mut count = 0;
    let mut inc = || {
        count += 1;
        count
    };
    println!("count = {}", inc());
    println!("count = {}", inc());

    // Closures as function parameters (Fn, FnMut, FnOnce)
    let doubled: Vec<i32> = vec![1, 2, 3].into_iter().map(|x| x * 2).collect();
    println!("{:?}", doubled);

    // filter
    let evens: Vec<i32> = (1..=10).filter(|x| x % 2 == 0).collect();
    println!("{:?}", evens);
}

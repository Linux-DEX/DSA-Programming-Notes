// closures_advanced.rs
// Closures: Fn, FnMut, FnOnce traits and move.

fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }
fn apply_mut<F: FnMut(i32) -> i32>(mut f: F, x: i32) -> i32 { f(x) }
fn apply_once<F: FnOnce() -> String>(f: F) -> String { f() }

fn main() {
    // Fn: immutable borrow of captured vars.
    let factor = 2;
    let double = |x| x * factor;
    println!("{}", apply(double, 5));

    // FnMut: mutable borrow.
    let mut acc = 0;
    let mut add = |x| { acc += x; acc };
    println!("{}", apply_mut(add, 10));
    println!("acc = {}", acc);

    // FnOnce: takes ownership.
    let s = String::from("hello");
    let consume = || s; // moves s
    println!("{}", apply_once(consume));
    // println!("{}", s); // ERROR: moved

    // move keyword: force capture by value (needed for threads).
    let data = vec![1, 2, 3];
    let t = std::thread::spawn(move || {
        println!("in thread: {:?}", data);
    });
    t.join().unwrap();

    // Returning a closure (must box, since size unknown).
    fn make_adder(n: i32) -> Box<dyn Fn(i32) -> i32> {
        Box::new(move |x| x + n)
    }
    let add5 = make_adder(5);
    println!("{}", add5(10));
}

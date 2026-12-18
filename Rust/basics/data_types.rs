// data_types.rs
// Scalar and compound data types.

fn main() {
    // Scalar types
    let a: i32 = -42;       // signed integer
    let b: u32 = 42;        // unsigned integer
    let c: f64 = 3.14;      // float
    let d: bool = true;     // boolean
    let e: char = 'R';      // char (4 bytes, Unicode)

    println!("{} {} {} {} {}", a, b, c, d, e);

    // Compound: tuple
    let tup: (i32, f64, char) = (500, 6.4, 'x');
    let (t1, t2, t3) = tup;          // destructuring
    println!("tuple: {} {} {}", t1, t2, t3);
    println!("tuple[1] = {}", tup.1); // index access

    // Compound: array (fixed size, same type)
    let arr = [1, 2, 3, 4, 5];
    println!("arr[0] = {}, len = {}", arr[0], arr.len());

    // Array of same value
    let zeros = [0; 5]; // [0, 0, 0, 0, 0]
    println!("zeros = {:?}", zeros);
}

// error_handling.rs
// Option, Result, panic, and the ? operator.

use std::fs::File;
use std::io::{self, Read};

fn main() {
    // Option
    let x: Option<i32> = Some(5);
    println!("{:?}", x.unwrap_or(0));

    // Result
    let f = File::open("hello.txt");
    match f {
        Ok(file) => println!("opened: {:?}", file),
        Err(e) => println!("error: {}", e),
    }

    // ? propagates errors (function must return Result).
    match read_username_from_file() {
        Ok(name) => println!("username: {}", name),
        Err(e) => println!("could not read: {}", e),
    }
}

fn read_username_from_file() -> Result<String, io::Error> {
    let mut f = File::open("hello.txt")?; // propagate if error
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)
}

// panic! aborts on unrecoverable errors.
// fn boom() { panic!("crash"); }

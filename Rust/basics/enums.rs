// enums.rs
// Enums, variants, and match expressions.

#[derive(Debug)]
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("Quit"),
            Message::Move { x, y } => println!("Move to ({},{})", x, y),
            Message::Write(t) => println!("Text: {}", t),
        }
    }
}

fn main() {
    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));
    println!("{:?}", home);
    println!("{:?}", loopback);

    let m = Message::Write(String::from("hello"));
    m.call();

    // Option<T> is an enum: Some(T) or None.
    let some_number: Option<i32> = Some(5);
    let absent: Option<i32> = None;

    match some_number {
        Some(n) => println!("got {}", n),
        None => println!("nothing"),
    }
    println!("{:?}", absent);

    // if let
    if let Some(n) = some_number {
        println!("if let: {}", n);
    }
}

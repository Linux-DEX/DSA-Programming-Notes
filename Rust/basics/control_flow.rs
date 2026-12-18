// control_flow.rs
// if/else, loop, while, for.

fn main() {
    let number = 7;

    // if is an expression.
    if number < 5 {
        println!("less than 5");
    } else if number == 5 {
        println!("equal to 5");
    } else {
        println!("greater than 5");
    }

    // `let` with if.
    let label = if number % 2 == 0 { "even" } else { "odd" };
    println!("{} is {}", number, label);

    // loop runs forever until break.
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2; // break with a value
        }
    };
    println!("loop result = {}", result);

    // while
    let mut n = 3;
    while n > 0 {
        println!("n = {}", n);
        n -= 1;
    }

    // for over a range
    for i in 1..=5 {
        print!("{} ", i);
    }
    println!();

    // for over an array
    let arr = [10, 20, 30];
    for v in arr {
        println!("v = {}", v);
    }
}

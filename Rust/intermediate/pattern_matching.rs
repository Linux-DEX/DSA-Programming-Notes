// pattern_matching.rs
// Pattern matching: match, if let, while let, and destructuring.

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Point,
}

fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rectangle(w, h) => w * h,
        Shape::Point => 0.0,
    }
}

fn main() {
    let shapes = [Shape::Circle(2.0), Shape::Rectangle(3.0, 4.0), Shape::Point];
    for s in &shapes {
        println!("area = {}", area(s));
    }

    // if let: handle one pattern, ignore the rest.
    let some = Some(42);
    if let Some(v) = some {
        println!("got {}", v);
    } else {
        println!("none");
    }

    // while let: loop while a pattern matches.
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("popped {}", top);
    }

    // Destructuring a tuple and a struct.
    let (a, b) = (10, 20);
    println!("a={}, b={}", a, b);

    struct Point { x: i32, y: i32 }
    let p = Point { x: 1, y: 2 };
    let Point { x, y } = p;
    println!("x={}, y={}", x, y);

    // Match guards.
    let n = 7;
    match n {
        x if x < 5 => println!("small"),
        x if x < 10 => println!("medium"),
        _ => println!("big"),
    }
}

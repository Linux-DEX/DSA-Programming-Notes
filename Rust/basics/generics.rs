// generics.rs
// Generic functions and structs.

// Generic function.
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// Generic struct.
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Generic with multiple type params.
struct Pair<A, B> {
    first: A,
    second: B,
}

fn main() {
    let nums = vec![34, 50, 25, 100, 65];
    println!("largest = {}", largest(&nums));

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("largest char = {}", largest(&chars));

    let p = Point { x: 5, y: 10 };
    println!("p.x = {}", p.x());

    let pair = Pair { first: 1, second: "one" };
    println!("{} {}", pair.first, pair.second);
}

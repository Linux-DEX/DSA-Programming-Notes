// operator_overloading.rs
// Operator overloading via std::ops traits.

use std::ops::{Add, Mul};

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point { x: i32, y: i32 }

impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point { x: self.x + other.x, y: self.y + other.y }
    }
}

impl Mul<i32> for Point {
    type Output = Point;
    fn mul(self, k: i32) -> Point {
        Point { x: self.x * k, y: self.y * k }
    }
}

// Indexing.
use std::ops::Index;
impl Index<usize> for Point {
    type Output = i32;
    fn index(&self, i: usize) -> &i32 {
        if i == 0 { &self.x } else { &self.y }
    }
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 3, y: 4 };
    println!("{:?}", p1 + p2);
    println!("{:?}", p1 * 3);
    println!("p1[0] = {}", p1[0]);
    println!("p1[1] = {}", p1[1]);
}

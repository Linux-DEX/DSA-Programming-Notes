// collections.rs
// Vec, String, HashMap.

use std::collections::HashMap;

fn main() {
    // Vec (growable array)
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    println!("{:?}", v);
    println!("v[1] = {}", v[1]);

    // vec! macro
    let v2 = vec![10, 20, 30];
    for x in &v2 {
        println!("{}", x);
    }

    // String
    let mut s = String::from("foo");
    s.push_str("bar");
    s.push('!');
    println!("{}", s);
    // Concatenation
    let a = String::from("Hello, ");
    let b = String::from("world");
    let c = a + &b; // a moved
    println!("{}", c);

    // HashMap
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    // entry API
    scores.entry(String::from("Blue")).or_insert(0);
    *scores.entry(String::from("Blue")).or_insert(0) += 5;
    for (k, val) in &scores {
        println!("{}: {}", k, val);
    }
    // get returns Option
    if let Some(score) = scores.get("Blue") {
        println!("Blue score = {}", score);
    }
}

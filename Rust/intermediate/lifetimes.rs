// lifetimes.rs
// Lifetimes: how long references are valid; lifetime annotations.

// The returned reference lives as long as both inputs (shorter of the two).
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// Struct holding a reference needs a lifetime.
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn level(&self) -> i32 { 3 }
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention: {}", announcement);
        self.part
    }
}

fn main() {
    let s1 = String::from("long string");
    let s2 = "short";
    let r = longest(&s1, s2);
    println!("longest = {}", r);

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first = novel.split('.').next().expect("no dot");
    let e = Excerpt { part: first };
    println!("excerpt: {}", e.part);
    println!("level: {}", e.level());

    // Static lifetime: lives for the whole program.
    let s: &'static str = "I live forever";
    println!("{}", s);
}

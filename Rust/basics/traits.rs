// traits.rs
// Traits: shared behavior, like interfaces.

pub trait Summary {
    fn summarize(&self) -> String;

    // Default implementation.
    fn preview(&self) -> String {
        format!("(preview) {}", self.summarize())
    }
}

struct Article {
    title: String,
    author: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{}, by {}", self.title, self.author)
    }
}

// Trait bound: accept any type implementing Summary.
fn notify(item: &impl Summary) {
    println!("Breaking: {}", item.summarize());
}

fn main() {
    let a = Article {
        title: String::from("Rust is great"),
        author: String::from("Buffy"),
    };
    println!("{}", a.summarize());
    println!("{}", a.preview());
    notify(&a);
}

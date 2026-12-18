// hrtb.rs
// Higher-ranked trait bounds (HRTB): for<'a> ...

// A function that works for any lifetime 'a.
fn apply_to_str<F>(f: F) where F: for<'a> Fn(&'a str) -> &'a str {
    let s = String::from("hello");
    let r = f(&s);
    println!("{}", r);
}

fn identity(s: &str) -> &str { s }

fn main() {
    apply_to_str(identity);

    // HRTB often appears with closures and trait objects involving references.
    // Example: a trait requiring a method valid for all lifetimes.
    trait ForAll {
        fn call<'a>(&self, x: &'a str) -> &'a str;
    }
    struct Id;
    impl ForAll for Id {
        fn call<'a>(&self, x: &'a str) -> &'a str { x }
    }
    let id = Id;
    println!("{}", id.call("hi"));
}

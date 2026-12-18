// macros.rs
// Macros: declarative (macro_rules!) and a peek at procedural.

// Declarative macro.
macro_rules! say_hello {
    () => { println!("Hello!"); };
    ($name:expr) => { println!("Hello, {}!", $name); };
}

macro_rules! vec_of {
    ($($x:expr),*) => {
        {
            let mut v = Vec::new();
            $(v.push($x);)*
            v
        }
    };
}

fn main() {
    say_hello!();
    say_hello!("Rust");

    let v = vec_of![1, 2, 3, 4];
    println!("{:?}", v);

    // Built-in macros.
    println!("file: {}, line: {}", file!(), line!());
    dbg!(v.len());

    // Procedural macros (derive, attribute, function-like) are defined in
    // separate crates with proc-macro = true. Example usage:
    // #[derive(Debug, Clone)] struct Foo { x: i32 }
    #[derive(Debug, Clone)]
    struct Foo { x: i32 }
    let f = Foo { x: 5 };
    println!("{:?}", f.clone());
}

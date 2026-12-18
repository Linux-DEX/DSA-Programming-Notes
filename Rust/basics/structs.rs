// structs.rs
// Defining and using structs; methods via impl.

struct User {
    username: String,
    email: String,
    active: bool,
}

// Tuple struct
struct Point(i32, i32);

// Unit struct
struct Marker;

impl User {
    // Associated function (constructor-like).
    fn new(username: String, email: String) -> Self {
        Self { username, email, active: true }
    }

    // Method (takes &self).
    fn summary(&self) -> String {
        format!("{} <{}>", self.username, self.email)
    }
}

fn main() {
    let u = User::new(String::from("alice"), String::from("a@b.com"));
    println!("{}", u.summary());
    println!("active: {}", u.active);

    let p = Point(3, 4);
    println!("point: {} {}", p.0, p.1);

    let _m = Marker;
}

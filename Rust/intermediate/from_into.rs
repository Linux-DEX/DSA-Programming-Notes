// from_into.rs
// From and Into: conversions between types.

#[derive(Debug)]
struct Celsius(f64);
#[derive(Debug)]
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

// Into is the reciprocal; implement From and get Into for free.
fn print_f(f: Fahrenheit) { println!("{:?}", f); }

// TryFrom / TryInto for fallible conversions.
use std::convert::TryFrom;
#[derive(Debug)]
struct Even(i32);
impl TryFrom<i32> for Even {
    type Error = &'static str;
    fn try_from(v: i32) -> Result<Self, Self::Error> {
        if v % 2 == 0 { Ok(Even(v)) } else { Err("not even") }
    }
}

fn main() {
    let c = Celsius(100.0);
    let f: Fahrenheit = c.into(); // Into via From
    println!("{:?}", f);
    print_f(Celsius(0.0).into());

    // TryFrom.
    println!("{:?}", Even::try_from(4));
    println!("{:?}", Even::try_from(5));

    // Common: String <-> &str, Vec, etc.
    let s: String = "hi".into();
    println!("{}", s);
}

// attributes.rs
// Attributes: cfg, derive, allow/warn/deny, conditional compilation.

// Conditional compilation.
#[cfg(target_os = "linux")]
fn linux_only() { println!("linux"); }

#[cfg(not(target_os = "linux"))]
fn linux_only() { println!("not linux"); }

// Feature-gated.
#[cfg(feature = "extra")]
fn extra() { println!("extra feature"); }

// Derive.
#[derive(Debug, Clone, PartialEq)]
struct Point { x: i32, y: i32 }

// Lint levels.
#[allow(dead_code)]
fn unused() {}

#[warn(unused_variables)]
fn w() { let x = 1; let _ = x; }

// Repr and other helper attributes.
#[repr(C)]
struct C { a: u8, b: u32 }

// Test attribute.
#[cfg(test)]
mod tests {
    #[test]
    fn it_works() { assert_eq!(2 + 2, 4); }
}

fn main() {
    linux_only();
    let p = Point { x: 1, y: 2 };
    println!("{:?}", p);
    unused();
    println!("attributes configure compile-time behavior.");
}

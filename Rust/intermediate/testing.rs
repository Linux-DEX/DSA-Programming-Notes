// testing.rs
// Testing: unit tests, integration tests, assertions.

// A function to test.
pub fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_add() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn add_negative() {
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    #[should_panic(expected = "boom")]
    fn panics() {
        panic!("boom");
    }

    #[test]
    fn result_test() -> Result<(), String> {
        if add(1, 1) == 2 { Ok(()) } else { Err("bad".into()) }
    }
}

fn main() {
    // Run tests with: cargo test
    println!("add(2,3) = {}", add(2, 3));
    println!("Run `cargo test` to execute the tests above.");
}

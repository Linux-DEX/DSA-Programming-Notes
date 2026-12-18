// async_traits.rs
// Async traits and async closures.

// Native async traits (RPITIT, Rust 1.75+).
trait AsyncReader {
    async fn read(&self) -> String;
}

struct S;
impl AsyncReader for S {
    async fn read(&self) -> String {
        // In real code: await IO here.
        "data".to_string()
    }
}

// Async closures (Rust 1.85+): async || { ... }
fn main() {
    // Calling async trait method requires a runtime; here just construct.
    let s = S;
    let _ = s.read();

    // Async closure example (conceptual):
    // let f = async || { 42 };
    // let v = f().await;

    // For dyn async traits, use async-trait crate (boxes futures).
    println!("native async traits use RPITIT; dyn needs boxing.");
}

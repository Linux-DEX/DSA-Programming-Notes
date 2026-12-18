// async_runtime.rs
// Async runtime: tokio spawn, select!, join! (conceptual; needs tokio crate).

// In a real project with tokio:
// #[tokio::main]
// async fn main() {
//     let h = tokio::spawn(async { 42 });
//     println!("{}", h.await.unwrap());
//     tokio::select! {
//         v = async { 1 } => println!("first: {}", v),
//         _ = tokio::time::sleep(std::time::Duration::from_millis(10)) => println!("timeout"),
//     }
// }

fn main() {
    // Without a runtime we only describe the concepts.
    println!("tokio::spawn runs a future on the runtime.");
    println!("select! races branches; join! waits for all.");
    println!("Add tokio = {{ features = [\"full\"] }} to Cargo.toml.");
}

// async_await.rs
// Async/await: futures, async fn, .await. (No runtime included here; std::future only.)

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

// A simple future that completes immediately.
struct Ready<T>(Option<T>);
impl<T> Future for Ready<T> {
    type Output = T;
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
        // Safety: we own the pin and do not move out of it.
        let this = unsafe { self.get_unchecked_mut() };
        match this.0.take() {
            Some(v) => Poll::Ready(v),
            None => Poll::Pending,
        }
    }
}

async fn fetch() -> i32 {
    // In real code: network/IO .await here.
    42
}

async fn greet(name: &str) -> String {
    format!("hello {}", name)
}

fn main() {
    // Futures are lazy: nothing runs until polled by a runtime.
    let _f = fetch();
    // We can't .await in main (not async) without a runtime.
    // Demonstrate building a future value type instead:
    let r = Ready(Some(7));
    // Poll manually is advanced; here just show the type.
    let _ = r;
    let _ = greet("rust");
    println!("async functions return futures (lazy).");
    println!("Use a runtime like tokio to .await them.");
}

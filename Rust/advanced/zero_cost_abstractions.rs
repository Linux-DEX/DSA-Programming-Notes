// zero_cost_abstractions.rs
// Zero-cost abstractions: generics monomorphize; iterators inline.

fn sum_generic<T: std::ops::Add<Output = T> + Default + Copy>(v: &[T]) -> T {
    let mut acc = T::default();
    for x in v { acc = acc + *x; }
    acc
}

fn main() {
    let v = vec![1, 2, 3, 4, 5];
    // Iterator chain compiles to a tight loop (no virtual calls).
    let sum: i32 = v.iter().map(|x| x * 2).filter(|x| x % 2 == 0).sum();
    println!("sum: {}", sum);

    // Generic function monomorphized per type T.
    println!("generic sum: {}", sum_generic(&v));

    // Trait objects (dyn) use vtables: dynamic dispatch cost.
    // Static dispatch (generics) is preferred for hot paths.
    println!("zero-cost: abstractions compile away.");
}

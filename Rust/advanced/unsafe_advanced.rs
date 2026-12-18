// unsafe_advanced.rs
// Unsafe advanced: raw slices, unsafe traits, splitting borrows.

fn main() {
    // Raw slices.
    let data = [1, 2, 3, 4];
    let ptr = data.as_ptr();
    let slice = unsafe { std::slice::from_raw_parts(ptr, data.len()) };
    println!("{:?}", slice);

    // Splitting borrows with unsafe (advanced; prefer safe patterns).
    let mut v = vec![1, 2, 3];
    let (a, b) = v.split_at_mut(1);
    println!("{:?} {:?}", a, b);

    // Union.
    union MyUnion { i: i32, f: f32 }
    let u = MyUnion { i: 42 };
    unsafe { println!("union i={}", u.i); }

    // unsafe trait with safety contract.
    unsafe trait Trusted { fn is_trusted(&self) -> bool; }
    struct T;
    unsafe impl Trusted for T { fn is_trusted(&self) -> bool { true } }
    let t = T;
    unsafe { println!("trusted: {}", t.is_trusted()); }
}

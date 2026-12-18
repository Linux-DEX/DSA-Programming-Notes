// drop_order_and_unsafe_mem.rs
// Drop order, ManuallyDrop, MaybeUninit, mem::transmute.

use std::mem::{self, ManuallyDrop, MaybeUninit};

struct A { name: &'static str }
impl Drop for A { fn drop(&mut self) { println!("drop {}", self.name); } }

fn main() {
    // Drop order: reverse declaration order within a scope.
    let _a = A { name: "a" };
    let _b = A { name: "b" };
    // prints b then a at end of scope

    // ManuallyDrop: prevent automatic drop.
    let md = ManuallyDrop::new(A { name: "md" });
    // ManuallyDrop::drop(&mut md); // manual drop
    let _ = md;

    // MaybeUninit: uninitialized memory.
    let mut arr: [MaybeUninit<i32>; 3] = unsafe { MaybeUninit::uninit().assume_init() };
    for (i, slot) in arr.iter_mut().enumerate() {
        slot.write(i as i32);
    }
    let arr: [i32; 3] = unsafe { mem::transmute(arr) };
    println!("{:?}", arr);

    // mem::replace / take.
    let mut v = vec![1, 2, 3];
    let old = mem::replace(&mut v, vec![]);
    println!("old={:?} new={:?}", old, v);

    // transmute (unsafe, must keep size equal).
    let x: u32 = 42;
    let y: i32 = unsafe { mem::transmute(x) };
    println!("{}", y);
}

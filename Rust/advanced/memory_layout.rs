// memory_layout.rs
// Memory layout: repr, alignment, padding, size_of.

use std::mem;

#[repr(C)]
struct CStruct { a: u8, b: u32 }

#[repr(packed)]
struct Packed { a: u8, b: u32 }

#[repr(transparent)]
struct Wrapper(i32);

#[repr(u8)]
enum Color { Red = 0, Green = 1, Blue = 2 }

fn main() {
    println!("CStruct size: {}, align: {}", mem::size_of::<CStruct>(), mem::align_of::<CStruct>());
    println!("Packed size: {}, align: {}", mem::size_of::<Packed>(), mem::align_of::<Packed>());
    println!("Wrapper size: {}", mem::size_of::<Wrapper>());
    println!("Color size: {}", mem::size_of::<Color>());

    // repr(C) matches C layout; repr(packed) removes padding; repr(transparent) for newtypes.
}

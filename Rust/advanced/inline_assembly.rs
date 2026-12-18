// inline_assembly.rs
// Inline assembly and intrinsics.

fn main() {
    // Inline assembly (stable since 1.59).
    #[cfg(target_arch = "x86_64")]
    unsafe {
        let mut x: u64 = 0;
        std::arch::asm!(
            "mov {0}, 42",
            out(reg) x,
        );
        println!("x = {}", x);
    }

    #[cfg(not(target_arch = "x86_64"))]
    println!("asm example is x86_64 only");

    // Intrinsics.
    let a: i32 = 5;
    let b = a.wrapping_add(1);
    println!("{}", b);

    // std::hint::black_box prevents optimization.
    let v = std::hint::black_box(42);
    println!("{}", v);

    // likely/unlikely hints exist in std::hint but may be unstable; omitted here.
}

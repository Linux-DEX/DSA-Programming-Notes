// simd.rs
// SIMD: portable SIMD (std::simd, nightly-ish but stabilized parts).

fn main() {
    // std::simd is still evolving; check edition/version.
    // Example with core::simd (nightly):
    // use std::simd::f32x4;
    // let a = f32x4::from_array([1.0, 2.0, 3.0, 4.0]);
    // let b = f32x4::from_array([5.0, 6.0, 7.0, 8.0]);
    // println!("{:?}", a + b);

    // Stable: std::arch intrinsics for specific targets.
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::*;
        unsafe {
            let a = _mm_set_ps(4.0, 3.0, 2.0, 1.0);
            let b = _mm_set_ps(8.0, 7.0, 6.0, 5.0);
            let c = _mm_add_ps(a, b);
            let mut out = [0f32; 4];
            _mm_storeu_ps(out.as_mut_ptr(), c);
            println!("{:?}", out);
        }
    }

    #[cfg(not(target_arch = "x86_64"))]
    println!("simd example is x86_64 only");

    println!("SIMD processes multiple data in one instruction.");
}

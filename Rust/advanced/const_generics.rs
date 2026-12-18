// const_generics.rs
// Const generics: generic over constant values.

struct ArrayWrapper<T, const N: usize> {
    data: [T; N],
}

impl<T: Default + Copy, const N: usize> ArrayWrapper<T, N> {
    fn new() -> Self {
        Self { data: [T::default(); N] }
    }
    fn len(&self) -> usize { N }
}

fn print_arr<T: std::fmt::Debug, const N: usize>(a: [T; N]) {
    println!("{:?}", a);
}

fn main() {
    let w = ArrayWrapper::<i32, 5>::new();
    println!("len = {}", w.len());

    let a = [1, 2, 3];
    print_arr(a);

    // Const generics enable fixed-size arrays in generics and compile-time sizes.
}

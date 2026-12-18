// variance.rs
// Variance: covariance, contravariance, invariance.

// &'a T is covariant in T and 'a.
// &mut T is invariant in T.
// fn(T) -> U is contravariant in T, covariant in U.

fn main() {
    // Covariance: a longer lifetime can be used where shorter is expected.
    let s: &'static str = "hi";
    let r: &str = s; // 'static coerces to shorter
    println!("{}", r);

    // Invariance of &mut T prevents unsound conversions.
    // let mut x: &mut &'static str = ...; // cannot become &mut &'a str freely

    // PhantomData<T> is covariant in T;
    // PhantomData<*mut T> is invariant in T (used for mutable pointers).
    use std::marker::PhantomData;
    struct Foo<T> { _p: PhantomData<T> }
    struct Bar<T> { _p: PhantomData<*mut T> }
    let _ = Foo::<i32> { _p: PhantomData };
    let _ = Bar::<i32> { _p: PhantomData };
    println!("variance is determined by how a type is used.");
}

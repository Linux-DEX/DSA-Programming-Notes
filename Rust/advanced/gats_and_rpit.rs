// gats_and_rpit.rs
// GATs and RPIT/TAIT: generic associated types and impl Trait.

// GAT: associated type with its own generics.
trait LendingIterator {
    type Item<'a> where Self: 'a;
    fn next<'a>(&'a mut self) -> Option<Self::Item<'a>>;
}

// RPIT: return position impl Trait.
fn make_iter() -> impl Iterator<Item = i32> {
    (0..5).map(|x| x * 2)
}

// TAIT: type alias impl Trait (unstable-ish; use in nightly).
// type MyIter = impl Iterator<Item = i32>;

fn main() {
    let v: Vec<i32> = make_iter().collect();
    println!("{:?}", v);

    // impl Trait in argument position: generic shorthand.
    fn print_all(items: impl IntoIterator<Item = i32>) {
        for x in items { print!("{} ", x); }
        println!();
    }
    print_all(vec![1, 2, 3]);

    println!("GATs enable lending iterators; RPIT hides concrete types.");
}

// iterators.rs
// Iterators: Iterator trait, adapters, collecting.

fn main() {
    let v = vec![1, 2, 3, 4, 5];

    // Basic iteration.
    for x in &v { print!("{} ", x); }
    println!();

    // Adapters: map, filter, take, skip.
    let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
    println!("doubled: {:?}", doubled);

    let evens: Vec<i32> = v.iter().copied().filter(|x| x % 2 == 0).collect();
    println!("evens: {:?}", evens);

    // fold (reduce).
    let sum: i32 = v.iter().fold(0, |acc, x| acc + x);
    println!("sum: {}", sum);

    // enumerate, zip.
    for (i, x) in v.iter().enumerate() {
        println!("index {} = {}", i, x);
    }

    let a = vec![1, 2, 3];
    let b = vec![10, 20, 30];
    let zipped: Vec<(i32, i32)> = a.iter().copied().zip(b.iter().copied()).collect();
    println!("zipped: {:?}", zipped);

    // Custom iterator.
    struct Counter { count: u32 }
    impl Iterator for Counter {
        type Item = u32;
        fn next(&mut self) -> Option<Self::Item> {
            self.count += 1;
            if self.count <= 5 { Some(self.count) } else { None }
        }
    }
    let c = Counter { count: 0 };
    let vals: Vec<u32> = c.collect();
    println!("counter: {:?}", vals);
}

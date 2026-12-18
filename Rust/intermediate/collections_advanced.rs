// collections_advanced.rs
// Advanced collections: HashMap, BTreeMap, HashSet, VecDeque, BinaryHeap.

use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};

fn main() {
    // HashMap.
    let mut scores: HashMap<&str, i32> = HashMap::new();
    scores.insert("alice", 10);
    scores.insert("bob", 20);
    println!("{:?}", scores.get("alice"));
    scores.entry("alice").and_modify(|v| *v += 5).or_insert(0);
    println!("{:?}", scores);

    // BTreeMap: sorted keys.
    let mut m: BTreeMap<i32, &str> = BTreeMap::new();
    m.insert(3, "c"); m.insert(1, "a"); m.insert(2, "b");
    for (k, v) in &m { print!("{}:{} ", k, v); }
    println!();

    // HashSet.
    let mut set: HashSet<i32> = HashSet::new();
    set.insert(1); set.insert(2); set.insert(1);
    println!("set: {:?}", set);

    // VecDeque: double-ended queue.
    let mut dq: VecDeque<i32> = VecDeque::new();
    dq.push_back(1); dq.push_front(0);
    println!("pop front: {:?}", dq.pop_front());

    // BinaryHeap: max-heap.
    let mut heap: BinaryHeap<i32> = BinaryHeap::new();
    heap.push(3); heap.push(1); heap.push(5);
    println!("max: {:?}", heap.pop());
}

// modules.rs
// Modules and visibility (single-file example using `mod`).

mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("added to waitlist");
        }
    }

    mod serving {
        // private
        fn take_order() {}
        pub fn _use() { take_order(); }
    }
}

// Re-export for convenience.
pub use front_of_house::hosting;

fn main() {
    // Absolute path
    crate::front_of_house::hosting::add_to_waitlist();
    // Via re-export
    hosting::add_to_waitlist();
}

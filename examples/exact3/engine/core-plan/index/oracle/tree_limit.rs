extern crate alloc;
mod index {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/src/lists/index/geometry.rs"
    ));
    pub fn capacity(n: usize) -> usize {
        SumTree::capacity(n).unwrap()
    }
}
fn main() {
    for n in [1_073_741_824, 1_073_741_825] {
        let count = index::capacity(n);
        println!("{n} {count}");
        assert_eq!(count, 2 * n.next_power_of_two());
    }
}

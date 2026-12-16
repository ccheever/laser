// Exercise the real private observer before the first index exists.
extern crate alloc;
mod pinned {
    include!(concat!(env!("RUST_TREE"), "/engine/core-plan/src/lists/index/geometry.rs"));

    pub fn collect() {
        for estimate in [0., -0., 44., -1., f64::INFINITY, f64::NAN] {
            let before = work::entries();
            let index = SizeIndex::new(estimate);
            let charge = work::entries() - before;
            let status = match index {
                Ok(_) => 0,
                Err(IndexError::InvalidHeight) => 1,
                Err(other) => panic!("{other}"),
            };
            println!("{}\t{status}\t{charge}", estimate.to_bits());
        }
    }
}
fn main() {
    pinned::collect();
}

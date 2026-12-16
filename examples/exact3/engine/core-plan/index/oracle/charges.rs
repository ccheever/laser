// Exercise the real private observer before the first index exists.
extern crate alloc;
mod pinned {
    include!(concat!(env!("RUST_TREE"), "/engine/core-plan/src/lists/index/geometry.rs"));

    pub fn collect() {
        let mut idx = SizeIndex::new(0.).unwrap();
        for leading in [0., -0., 1., 2.] {
            idx.set_leading(leading);
            for viewport in [0., -0., 1., 2., 3., f64::INFINITY, f64::NAN] {
                let result = idx.max_offset(viewport);
                println!("max\t{}\t{}\t{}", leading.to_bits(), viewport.to_bits(), result.to_bits());
            }
        }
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

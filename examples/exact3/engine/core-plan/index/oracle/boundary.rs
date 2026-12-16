extern crate alloc;

mod pinned {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/src/lists/index/geometry.rs"
    ));
    include!("../../oracle/traces.rs");

    fn status(error: &IndexError) -> u32 {
        panic!("unexpected refusal {error}");
    }

    pub fn collect() {
        let mut index = Trace::new("index_measurement_edges", 1.);
        index.do_op(20, &[0, 1, 0, bits(2.)]);
        index.replace(&["row"], None);
        index.do_op(18, &[0, bits(1.)]);
        index.do_op(20, &[1, 1, 1, bits(2.)]);
        index.measure(0, 1.);
        index.do_op(18, &[0, bits(1.)]);
        index.do_op(21, &[]);
        index.do_op(18, &[0, bits(1.)]);
    }
}

fn main() {
    pinned::collect();
}

// Diagnostic for an open R12 difference. Exit 1 while the two states diverge.
extern crate alloc;
mod stock {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/core-plan/src/lists/index/geometry.rs"
    ));
}
mod port {
    include!("adapter/index.rs");
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    macro_rules! read {
        ($m:ident, $cast:ty) => {{
            let mut index = $m::SizeIndex::new(1.).unwrap();
            index
                .replace_keys(vec!["x".into(), "y".into()], None)
                .unwrap();
            index.arm();
            index.set_leading(3.);
            index.push_back("z".into()).unwrap();
            $m::work::count((u64::MAX - 1 - $m::work::entries()) as $cast);
            let refused =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| index.rollback()))
                    .is_err();
            (refused, $m::work::entries(), index.len(), index.leading())
        }};
    }
    let expected = read!(stock, usize);
    let actual = read!(port, u64);
    println!("stock {expected:?} K {actual:?}");
    if expected != actual {
        std::process::exit(1);
    }
}

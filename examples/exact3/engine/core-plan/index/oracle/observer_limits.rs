extern crate alloc;
mod stock {
    include!(concat!(env!("RUST_TREE"), "/engine/core-plan/src/lists/index/geometry.rs"));
}
mod port {
    include!("adapter/index.rs");
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for n in [usize::MAX, 1, 0, 13, usize::MAX - 3] {
        let expected = std::panic::catch_unwind(|| stock::work::count(n)).is_err();
        let actual = std::panic::catch_unwind(|| port::work::count(n as u64)).is_err();
        assert_eq!(expected, actual);
        assert_eq!(stock::work::entries(), port::work::entries());
    }
    println!("matched observer limits");
}

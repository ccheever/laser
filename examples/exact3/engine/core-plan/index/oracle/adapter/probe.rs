mod reference {
    include!(concat!(env!("RUST_TREE"), "/engine/core-plan/src/lists/index/geometry.rs"));
}

fn extra_calls() {
    macro_rules! snapshot {
        ($ty:ty) => {{
            let mut index = <$ty>::new(2.).unwrap();
            index.replace_keys(vec!["a".into(), "b".into()], None).unwrap();
            let snapshot = index.order();
            let window = index.window(0., 1., [Some("b"), None]).unwrap();
            let anchor = index.capture_anchor(3., 1., true).unwrap();
            let follows = <$ty>::follows_end(&anchor);
            index.arm();
            index.push_back("c".into()).unwrap();
            index.disarm();
            index.rollback();
            let total = index.preview_heights().total_height();
            index.invalidate_all().unwrap();
            let key = index.key(1).unwrap().to_string();
            (snapshot, format!("{window:?}"), follows, index.len(), total.to_bits(), key)
        }};
    }
    assert_eq!(snapshot!(reference::SizeIndex), snapshot!(SizeIndex));
}

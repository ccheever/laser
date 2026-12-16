extern crate alloc;
use std::rc::Rc;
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
    let original: Rc<str> = Rc::from("same");
    let other: Rc<str> = Rc::from("same");
    assert!(!Rc::ptr_eq(&original, &other));
    let next: Rc<str> = Rc::from("next");
    macro_rules! exercise {
        ($m:ident) => {{
            let mut s = $m::SizeIndex::new(1.).unwrap();
            let mut checks = 0;
            let mut check = |s: &$m::SizeIndex, keys: &[&Rc<str>]| {
                let order = s.order();
                assert_eq!(order.len(), keys.len());
                assert!(s.shared_key(keys.len()).is_none());
                for (i, k) in keys.iter().enumerate() {
                    assert!(Rc::ptr_eq(k, s.shared_key(i).unwrap()));
                    assert!(Rc::ptr_eq(k, &order[i]));
                    checks += 2;
                }
            };
            s.arm();
            s.push_back(original.clone()).unwrap();
            s.rollback();
            check(&s, &[]);
            s.replace_keys(vec![original.clone(), next.clone()], None)
                .unwrap();
            let snapshot = s.order();
            s.replace_keys(vec![other.clone(), next.clone()], None)
                .unwrap();
            check(&s, &[&original, &next]);
            s.arm();
            s.splice_keys(0, 1, vec![(other.clone(), Some(0))]).unwrap();
            check(&s, &[&other, &next]);
            s.arm();
            assert!(s.push_front(original.clone()).is_err());
            assert!(
                s.replace_keys(vec![original.clone(), other.clone()], None)
                    .is_err()
            );
            check(&s, &[&other, &next]);
            assert!(!s.pop_front().unwrap());
            assert!(!s.pop_back().unwrap());
            s.replace_keys(vec![], None).unwrap();
            s.push_front(original.clone()).unwrap();
            s.push_front(next.clone()).unwrap();
            check(&s, &[&next, &original]);
            s.rollback();
            check(&s, &[&original, &next]);
            s.arm();
            s.replace_keys(vec![other.clone()], None).unwrap();
            s.disarm();
            s.rollback();
            check(&s, &[&other]);
            drop(s);
            assert!(Rc::ptr_eq(&snapshot[0], &original));
            assert!(Rc::ptr_eq(&snapshot[1], &next));
            checks + 2
        }};
    }
    let expected = exercise!(stock);
    let actual = exercise!(port);
    assert_eq!(actual, expected);
    for key in [&original, &other, &next] {
        assert_eq!(Rc::strong_count(key), 1);
    }
    println!("{actual} pointer checks");
}

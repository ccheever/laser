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
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info
            .location()
            .is_some_and(|where_| where_.file().ends_with("observer_limits.rs"))
        {
            previous(info);
        }
    }));
    let checks = around_limit();
    for n in [usize::MAX, 1, 0, 13, usize::MAX - 3] {
        let expected = std::panic::catch_unwind(|| stock::work::count(n)).is_err();
        let actual = std::panic::catch_unwind(|| port::work::count(n as u64)).is_err();
        assert_eq!(expected, actual);
        assert_eq!(stock::work::entries(), port::work::entries());
    }
    println!("matched observer limits {checks}");
}

fn around_limit() -> usize {
    let mut checks = 0;
    // Each trial uses a fresh thread so a wrapped counter never affects
    // another comparison. Observe the old rows again after a caught panic.
    for op in 0..9 {
        for left in 0..=28 {
            std::thread::spawn(move || {
                macro_rules! sample {
                    ($m:ident, $size:ty) => {{
                        let mut s = $m::SizeIndex::new(1.).unwrap();
                        if op != 1 && op != 4 {
                            s.replace_keys(vec!["x".into(), "y".into()], None).unwrap();
                        }
                        if op == 5 || op == 6 {
                            s.arm();
                            s.set_leading(3.);
                        }
                        $m::work::count((u64::MAX - left - $m::work::entries()) as $size);
                        let failed =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
                                7 => s.push_back("z".into()).unwrap(),
                                8 => s.push_front("z".into()).unwrap(),
                                0 => {
                                    s.prefix(1).unwrap();
                                }
                                1 | 2 => {
                                    s.replace_keys(vec!["y".into(), "z".into()], None).unwrap()
                                }
                                3 | 5 => s.resize(3., 1., &[]).unwrap(),
                                6 => s.splice_keys(0, 2, vec![("z".into(), None)]).unwrap(),
                                4 => s
                                    .splice_keys(0, 0, vec![("x".into(), None), ("y".into(), None)])
                                    .unwrap(),
                                _ => unreachable!(),
                            }))
                            .is_err();
                        if op == 5 || op == 6 {
                            s.rollback();
                        }
                        (
                            failed,
                            s.leading().to_bits(),
                            s.padded_extent_definitely_fits(f32::MAX as f64 / 12.),
                            $m::work::entries(),
                            s.len(),
                            s.item_gap().to_bits(),
                            s.order(),
                        )
                    }};
                }
                let expected = sample!(stock, usize);
                let actual = sample!(port, u64);
                assert_eq!(expected, actual, "op {op} remaining {left}");
            })
            .join()
            .unwrap();
            checks += 1;
        }
    }
    checks
}

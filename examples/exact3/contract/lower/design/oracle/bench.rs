use std::{hint::black_box, time::Instant};
include!(concat!(env!("DESIGN_LIB"), "/abi/design.rs"));

fn main() {
    let inputs = [
        "line 268435456",
        "line 536870911 and line 000268435458.",
        "unrelated",
        "line 536870912",
        "line 999999999999999999999",
    ];
    let n = 10000;
    let k = |s: &str| {
        let mut b = vec![0; s.len()];
        let len = ffi::cl_package_unband(s.as_bytes(), &mut b).unwrap();
        b.truncate(len as usize);
        String::from_utf8(b).unwrap()
    };
    for s in inputs {
        assert_eq!(k(s), contract_lower::package_unband(s));
    }
    let time = |f: fn(&str) -> String| {
        let start = Instant::now();
        for _ in 0..n {
            for s in inputs {
                black_box(f(black_box(s)));
            }
        }
        start.elapsed().as_nanos()
    };
    let r = contract_lower::package_unband;
    if let Some(which) = std::env::args().nth(1) {
        for _ in 0..10 {
            black_box(time(if which == "K" { k } else { r }));
        }
        return;
    }
    for i in 0..13 {
        let (rust, laser) = if i % 2 == 0 {
            (time(r), time(k))
        } else {
            let a = time(k);
            (time(r), a)
        };
        println!("{i},{rust},{laser},{}", time(r));
    }
}

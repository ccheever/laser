use contract_syntax::{parse_source, Expr, Node};
use contract_types::{check_all_expanded, infer, Ref, Ty};
use std::{hint::black_box, time::Instant};
include!("meter.rs");
include!("abi/timed.rs");

fn rust() -> bool {
    let file = parse_source(black_box(include_str!("pattern.source")), 47).unwrap();
    let checked = check_all_expanded(&file, true, |_| false, None).unwrap();
    let root = &checked.expanded.root;
    let scope = checked
        .types
        .component_scope(root, &checked.types.components[0]);
    let shapes = &checked.types.shapes;
    let Node::Match { subject, some, .. } = &root.view[0] else {
        return false;
    };
    let Ty::Option(item) = infer(subject, &scope, shapes).unwrap() else {
        return false;
    };
    let Node::Element { positional, .. } = &some.1[0] else {
        return false;
    };
    let Expr::Member(receiver, _, _) = &positional[0] else {
        return false;
    };
    for ty in [*item, Ty::Unknown] {
        let mut frame = scope.clone();
        frame.push_region(Some((some.0.clone(), Ref::Bound(0), ty)));
        if infer(receiver, &frame, shapes).unwrap().to_string() != "ResultRow"
            || infer(&positional[0], &frame, shapes).unwrap() != Ty::Number
        {
            return false;
        }
    }
    true
}

fn laser() -> bool {
    let mut scratch = [0u64; 4096];
    ffi::ct_live_2(&mut scratch).unwrap() == 0
}

fn main() {
    let arms: [fn() -> bool; 3] = [rust, rust, laser];
    if let Some(arm) = std::env::args().nth(1) {
        let f = arms[arm.parse::<usize>().unwrap()];
        for _ in 0..256 {
            assert!(black_box(f)());
        }
        return;
    }
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 64 } {
                assert!(f());
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "Rust allocator arm {at} requests {} bytes {}",
                    after.0 - before.0,
                    after.1 - before.1
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", samples[0], samples[1], samples[2]);
        }
    }
}

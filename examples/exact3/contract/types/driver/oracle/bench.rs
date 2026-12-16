use contract_syntax::Span;
use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

// Copy an action branch, resolve a region binding from one frame out,
// and read the last write. Include construction and release in both arms.
macro_rules! branch {
    ($api:ident, $id:expr) => {{
        use $api::{Ref, Scope, Ty};
        let mut base = Scope::default();
        let site = Span::at(10, 7, 8, $id);
        base.push(vec![("prop".into(), Ref::Prop($id), Ty::Number)]);
        base.push_write_id(site, $id);
        let mut child = base.clone();
        child.enter_action();
        child.push_each("row", Some("i"), Ty::String);
        child.push_region(None);
        child.push_write_id(site, !$id);
        let Some((Ref::Item(depth), Ty::String)) = child.lookup("row") else {
            panic!("missing row")
        };
        let Some((Ref::Prop(prop), Ty::Number)) = child.lookup("prop") else {
            panic!("missing prop")
        };
        let hidden = child.lookup("missing").is_none();
        let outer = base.write_id(site).unwrap();
        let inner = child.write_id(site).unwrap();
        child.pop();
        let n = child.region_depth();
        child.leave_action();
        [
            depth,
            prop,
            hidden as u32,
            outer,
            inner,
            n,
            child.in_action() as u32,
        ]
    }};
}

fn main() {
    let stock = |id: u32| branch!(contract_types, id);
    let port = |id: u32| branch!(adapted_types, id);
    let arms: [fn(u32) -> [u32; 7]; 3] = [stock, stock, port];
    for i in 0..1024 {
        assert_eq!(stock(i), port(i), "case {i}");
    }
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for id in 0..if cfg!(trace) { 1 } else { 1024 } {
                black_box(f(black_box(id)));
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "branch arm {at} allocations {} bytes {} per branch",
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

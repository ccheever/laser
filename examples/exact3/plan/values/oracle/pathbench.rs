extern crate alloc;
#[path = "adapter/transport.rs"]
mod tx;
use exact_plan::{builder::PlanBuilder, mismatch, TypeKind, Value as V};
use std::{hint::black_box, time::Instant};

mod k {
    include!(env!("PLAN_BINDINGS"));
}

fn main() {
    let mut b = PlanBuilder::new(1, 1);
    let string = b.primitive(TypeKind::String);
    let station = b.record("Station", &[("id", string), ("name", string)]);
    let stations = b.list(station);
    let v = V::list(vec![
        V::record(vec![V::str("a"), V::str("A")]),
        V::record(vec![V::str("b"), V::Bool(false)]),
    ]);
    let p = b.plan();
    let expected = mismatch(p, &v, stations);
    eprintln!(
        "schema={} input={} output={}",
        tx::schema(p).len(),
        tx::input(&v).len(),
        expected.len()
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..8192 {
            let plan = black_box(p);
            let val = black_box(&v);
            let text = if laser {
                let mut output = vec![0; 256];
                let n = k::plan_values_call(
                    7,
                    stations.0,
                    &tx::input(val),
                    &tx::schema(plan),
                    &[],
                    &mut output,
                )
                .unwrap();
                output.truncate(n as usize);
                String::from_utf8(output).unwrap()
            } else {
                mismatch(plan, val, stations)
            };
            assert_eq!(black_box(text), expected);
        }
        start.elapsed().as_nanos()
    };
    measure(false);
    measure(true);
    println!("pair,rust_ns,k_ns,rust_control_ns");
    for i in 0..15 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
        println!("{i},{r},{k},{}", measure(false));
    }
}

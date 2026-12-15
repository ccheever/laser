// Compile both board implementations in this optimized client. They
// share the very same locked dependencies and transport types.
#[path = "../src/lib.rs"]
mod port;
#[path = "../src/reference.rs"]
mod reference;
#[allow(dead_code)]
#[path = "vectors.rs"]
mod support;
use exact_session_host::{About, Hosts};
use exact_studio_api::{Bounds, Op, Refused, Scenario, Studio};
use std::{hint::black_box, path::PathBuf, sync::Arc, time::Instant};

fn selection() -> Op {
    Op::Select(black_box("detail").into())
}
fn run(board: &mut impl Studio, expected: &Refused, n: u32) -> u128 {
    let start = Instant::now();
    for _ in 0..n {
        let e = black_box(&mut *board).call(selection()).unwrap_err();
        assert_eq!(&e, expected);
    }
    start.elapsed().as_nanos()
}
fn main() {
    let app = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../apps/notes");
    let scratch = std::env::temp_dir();
    let hosts = Arc::new(Hosts::default().carrier(
        "engine",
        Arc::new(|app, _| {
            Ok(Box::new(support::Dummy(About {
                host: "engine".into(),
                design: exact_session_host::revision(app)?,
                platform: None,
                refuses: vec![],
            })))
        }),
    ));
    let bounds = Bounds {
        live: 2,
        refreshes: 1,
    };
    let mut stock =
        reference::Board::new(&app, &scratch.join("stock"), hosts.clone(), bounds).unwrap();
    let mut k = port::Board::new(&app, &scratch.join("k"), hosts, bounds).unwrap();
    let op = Op::Declare(
        ["list", "outstanding", "detail"]
            .into_iter()
            .map(|name| Scenario {
                name: name.into(),
                url: "/".into(),
                host: "engine".into(),
                prefix: vec![],
                reads: vec![],
                fixture: vec![],
                cached: None,
            })
            .collect(),
    );
    assert_eq!(stock.call(op.clone()).unwrap(), k.call(op).unwrap());
    for name in ["list", "outstanding"] {
        let select = Op::Select(name.into());
        assert_eq!(stock.call(select.clone()).unwrap(), k.call(select).unwrap());
    }
    let expected = stock.call(selection()).unwrap_err();
    run(&mut stock, &expected, 2000);
    run(&mut k, &expected, 2000);
    let n = 20000;
    println!("workload,iterations,round,rust_ns,k_ns,control_rust_ns");
    for i in 0..10 {
        let (a, b);
        if i % 2 == 0 {
            a = run(&mut stock, &expected, n);
            b = run(&mut k, &expected, n);
        } else {
            b = run(&mut k, &expected, n);
            a = run(&mut stock, &expected, n);
        }
        let control = run(&mut stock, &expected, n);
        println!("live_bound,{n},{i},{a},{b},{control}");
    }
}

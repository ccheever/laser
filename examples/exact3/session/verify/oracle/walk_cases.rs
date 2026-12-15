use crate::{
    child::Journal,
    urls::Projection,
    walk::{self, laser as k, Input},
    world::World,
    Options, Seed,
};
use exact_core_engine::{Compiled, CoreEngine};
use exact_session_verify_api::Merge;
use serde_json::json;
pub fn run() {
    for (tag, s, n, x) in [
        (1, "/π", 0, Input::Open("/π".into())),
        (2, "", 42, Input::Press(42)),
        (3, "", 0, Input::Scroll(0)),
        (4, "", 0, Input::Back),
        (5, "", 1.5f64.to_bits(), Input::Timer(1.5)),
        (5, "", (-0.0f64).to_bits(), Input::Timer(-0.0)),
        (5, "", f64::NAN.to_bits(), Input::Timer(f64::NAN)),
    ] {
        assert_eq!(x.to_string(), k::label(&x));
        println!("{}", json!([tag, s, n, x.to_string()]));
    }
    check().unwrap();
    gestures().unwrap();
}
fn check() -> Result<(), String> {
    let path = std::path::Path::new(env!("RUST_TREE"))
        .join("session/verify/tests/apps/url-round-trip/app.contract");
    let compiled = Compiled::for_verification(&path)?;
    let plan = compiled.plan();
    let projection = Projection::new(plan)?;
    let journal = Journal::default();
    let ctx = walk::Context::new("nav", &journal, &projection, plan);
    let make = || CoreEngine::compiled(&compiled, crate::SESSION);

    for merge in [Merge::Key, Merge::Path, Merge::ExactState] {
        for (budget, depth, seed) in [
            (0, 2, None),
            (1, 0, None),
            (8, 2, None),
            (4, 2, Some(Seed::CutClaimsWhole)),
            (8, 3, Some(Seed::ExactForceHashCollision)),
        ] {
            let opts = Options {
                budget,
                depth,
                seed,
                merge,
                ..Options::default()
            };
            let roots = ["/".into(), "/".into(), "/products/1".into()];
            let probe = |laser: bool| {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if laser {
                        k::walk(&make, &mut World::new(None), &roots, &ctx, &opts)
                    } else {
                        walk::walk(&make, &mut World::new(None), &roots, &ctx, &opts)
                    }
                }))
                .map_err(|p| p.downcast_ref::<String>().unwrap().clone())
            };
            let (mut a, mut b) = match (probe(false), probe(true)) {
                (Ok(a), Ok(b)) => (a?, b?),
                (Err(x), Err(y)) => {
                    assert_eq!(merge, Merge::ExactState);
                    assert_eq!(x, y);
                    assert!(x.starts_with("index out of bounds:"));
                    eprintln!("exact-state budget={budget}: {x}");
                    continue;
                }
                _ => panic!("walk panic mismatch {merge:?} {budget} {depth}"),
            };
            a.walked.elapsed_ms = 0;
            b.walked.elapsed_ms = 0;
            assert_eq!(a.walked, b.walked);
            assert_eq!(a.scene_limits, b.scene_limits);
            assert_eq!(a.refused, b.refused);
            assert_eq!(a.declined, b.declined);
            assert_eq!(a.panicked, b.panicked);
            assert_eq!(a.states.len(), b.states.len());
            for (x, y) in a.states.iter().zip(&b.states) {
                assert_eq!(x.path, y.path);
                assert_eq!(x.parent, y.parent);
                assert_eq!(x.observed.key, y.observed.key);
                assert_eq!(x.action, y.action);
                assert_eq!(x.writes, y.writes);
            }
        }
    }
    eprintln!("walk 15 bounded route traversals");
    Ok(())
}
pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let input = Input::Timer(123.45);
    eprintln!(
        "walk job=96 rust_capacity={} k_capacity={}",
        input.to_string().capacity(),
        k::label(&input).capacity()
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..32768 {
            black_box(if laser {
                k::label(black_box(&input))
            } else {
                black_box(&input).to_string()
            });
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("walk {r} {k} {}", measure(false));
    }
}

fn gestures() -> Result<(), String> {
    let path = std::path::Path::new(env!("RUST_TREE")).join("apps/apple-gestures/app.contract");
    let compiled = Compiled::for_verification(&path)?;
    let plan = compiled.plan();
    let projection = Projection::new(plan)?;
    let journal = Journal::default();
    let ctx = walk::Context::new("", &journal, &projection, plan);
    let make = || CoreEngine::compiled(&compiled, crate::SESSION);
    let roots = ["/".into()];
    for (budget, depth) in [(64, 3), (256, 4)] {
        let opts = Options {
            budget,
            depth,
            merge: Merge::ExactState,
            ..Options::default()
        };
        let mut a = walk::walk(&make, &mut World::new(None), &roots, &ctx, &opts)?;
        let mut b = k::walk(&make, &mut World::new(None), &roots, &ctx, &opts)?;
        let offered = a
            .states
            .iter()
            .filter(|s| s.path.len() <= depth as usize)
            .map(|s| s.observed.scrolls.len())
            .max()
            .unwrap();
        assert!(
            offered >= 2,
            "apple-gestures needs multiple scrolls at depth {depth}"
        );
        a.walked.elapsed_ms = 0;
        b.walked.elapsed_ms = 0;
        assert_eq!(a.walked, b.walked);
        assert_eq!(a.panicked, b.panicked);
        assert_eq!(a.refused, b.refused);
        assert_eq!(a.declined, b.declined);
        assert_eq!(a.scene_limits, b.scene_limits);
        assert_eq!(a.states.len(), b.states.len());
        for (x, y) in a.states.iter().zip(&b.states) {
            assert_eq!(x.path, y.path);
            assert_eq!(x.observed.scrolls, y.observed.scrolls);
            assert_eq!(x.observed.key, y.observed.key);
            assert_eq!(x.parent, y.parent);
            assert_eq!(x.writes, y.writes);
            assert_eq!(x.action, y.action);
        }
        eprintln!(
            "apple-gestures exact state budget={budget} depth={depth} scrolls={offered} states={}",
            a.states.len()
        );
    }
    Ok(())
}

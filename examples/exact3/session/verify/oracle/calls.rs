use crate::{
    call_failures as r, child::Journal, replay, urls::Projection, walk, world::World, Options, Seed,
};
use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::Reply;
use serde_json::json;
mod k {
    include!("adapter/call_failures.rs");
}
pub fn run() {
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/session/verify/src/requests_tests.rs"
    ));
    assert!(tests.contains("fn app_failure_law("));
    for dependent in [false, true] {
        for calls in [1, 8] {
            compare(calls, dependent, false).unwrap();
        }
    }
    eprintln!("calls 4 fixtures 12 probes");
}
pub fn bench() {
    compare(1, false, true).unwrap()
}
fn compare(calls: usize, dependent: bool, bench: bool) -> Result<(), String> {
    let dir = replay::Dir(replay::fresh()?);
    let app = dir.0.join("app.contract");
    let mut text = String::from("type Item = {\n  title: string,\n}\n\ncomponent Calls:\n");
    for n in 0..calls {
        if dependent {
            text += &format!(
                "  resource first{n} = load(\"{n}\") as shape Item else empty(title=\"Pending\")\n"
            );
            text +=
                &format!("  resource item{n} = load(first{n}.title) as shape Item else empty()\n");
        } else {
            text += &format!("  resource item{n} = load(\"{n}\") as shape Item else empty()\n");
        }
    }
    text += "  view:\n    column:\n";
    for n in 0..calls {
        if dependent {
            text += &format!("      text `${{failed(first{n})}}`\n");
        }
        text += &format!("      text `${{failed(item{n})}}`\n");
    }
    std::fs::write(&app, text).map_err(|e| e.to_string())?;
    let compiled = Compiled::new(&app)?;
    let plan = compiled.plan();
    let projection = Projection::new(plan)?;
    let journal = Journal::default();
    let ctx = walk::Context::new("", &journal, &projection, plan);
    let opts = Options {
        depth: 0,
        budget: 1,
        seed: None,
        ..Options::default()
    };
    let make = || CoreEngine::compiled(&compiled, crate::SESSION);
    let answer = |_: &str, _: &[u8]| {
        Reply::Called(Ok(exact_plan::Value::record(vec![
            exact_plan::Value::from("Loaded"),
        ])
        .to_bytes()))
    };
    let mut world = World::new(Some(Box::new(answer)));
    let result = walk::walk(&make, &mut world, &["/".into()], &ctx, &opts)?;
    let seen = &result.states[0];
    let released = walk::drive(&mut make()?, &mut world, &seen.path)??;
    if bench {
        use std::{hint::black_box, time::Instant};
        eprintln!(
            "call_failures inline_rust={} inline_k={} job_bytes=48",
            std::mem::size_of::<r::Checks>(),
            std::mem::size_of::<k::Checks>()
        );
        let mut measure = |laser: bool| {
            let start = Instant::now();
            for _ in 0..16 {
                if laser {
                    let mut got = k::Checks::default();
                    got.check(seen, &released.calls, &make, &mut world, &ctx, None);
                    black_box(got);
                } else {
                    let mut want = r::Checks::default();
                    want.check(seen, &released.calls, &make, &mut world, &ctx, None);
                    black_box(want);
                }
            }
            start.elapsed().as_nanos()
        };
        black_box((measure(true), measure(false)));
        for i in 0..21 {
            let a = measure(i % 2 == 1);
            let b = measure(i % 2 == 0);
            let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
            println!("call_failures {r} {k} {}", measure(false));
        }
        return Ok(());
    }
    for seed in [
        None,
        Some(Seed::CallSkipsLaterCancelled),
        Some(Seed::RequestSkipsPresentation),
    ] {
        let mut want = r::Checks::default();
        let mut got = k::Checks::default();
        want.check(seen, &released.calls, &make, &mut world, &ctx, seed);
        got.check(seen, &released.calls, &make, &mut world, &ctx, seed);
        assert_eq!(got.gap, want.gap);
        assert_eq!(got.candidates.len(), want.candidates.len());
        assert_eq!(
            (got.releases, got.cancelled, got.outcomes),
            (want.releases, want.cancelled, want.outcomes)
        );
        assert!(want.outcomes > 0);
        let tickets: Vec<_> = released
            .calls
            .latest
            .iter()
            .map(|t| {
                [
                    released.calls.cancelled.contains(t),
                    released.calls.cancelled_at_release.contains(t),
                ]
            })
            .collect();
        println!(
            "{}",
            json!([
                seed == Some(Seed::CallSkipsLaterCancelled),
                tickets,
                want.releases,
                want.cancelled,
                want.outcomes
            ])
        );
    }
    Ok(())
}

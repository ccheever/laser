use crate::{child::Journal, replay, urls::Projection, walk, world::World, Options};
use exact_core_engine::{Compiled, CoreEngine};
use serde_json::json;
#[allow(dead_code)]
mod k {
    include!("adapter/failure_replay.rs");
}
pub fn run() {
    compare(false).unwrap()
}
pub fn bench() {
    compare(true).unwrap()
}
fn compare(bench: bool) -> Result<(), String> {
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/session/verify/src/requests_tests.rs"
    ));
    let source = tests
        .split("fn complete_failure_reproduction")
        .nth(1)
        .unwrap()
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    let dir = replay::Dir(replay::fresh()?);
    let entry = dir.0.join("app.contract");
    std::fs::write(&entry, source).unwrap();
    let compiled = Compiled::for_verification(&entry)?;
    let plan = compiled.plan();
    let projection = Projection::new(plan)?;
    let journal = Journal::default();
    let context = walk::Context::new("", &journal, &projection, plan);
    let options = Options {
        depth: 0,
        budget: 1,
        ..Options::default()
    };
    let make = || CoreEngine::compiled(&compiled, crate::SESSION);
    let walked = walk::walk(
        &make,
        &mut World::new(None),
        &["/".into()],
        &context,
        &options,
    )?;
    let carry = exact_session::built_carrier();
    let base = |path: &[walk::Input], panics| {
        replay::replay(
            &dir.0,
            carry.clone(),
            (path, panics),
            ("", &journal),
            None,
            |_| Ok(()),
        )
    };
    let candidates = walked.requests.oracle_candidates();
    assert_eq!(candidates.len(), 5);
    for original in candidates {
        let candidate = k::Candidate {
            target: original.target,
            path: original.path.clone(),
            base: original.base,
            key: original.key,
            kind: original.kind,
            work: original.work.clone(),
        };
        let detail = original.detail();
        assert_eq!(candidate.detail(), detail);
        if bench {
            use std::{hint::black_box, time::Instant};
            eprintln!("failure_replay inline_rust={} inline_k={} detail_capacity_rust={} detail_capacity_k={}",std::mem::size_of_val(original),std::mem::size_of_val(&candidate),detail.capacity(),candidate.detail().capacity());
            let measure = |laser: bool| {
                let start = Instant::now();
                for _ in 0..32768 {
                    black_box(if laser {
                        black_box(&candidate).detail()
                    } else {
                        black_box(original).detail()
                    });
                }
                start.elapsed().as_nanos()
            };
            black_box((measure(true), measure(false)));
            for i in 0..21 {
                let a = measure(i % 2 == 1);
                let b = measure(i % 2 == 0);
                let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
                println!("failure_replay {r} {k} {}", measure(false));
            }
            return Ok(());
        }
        let a = original.reproduce(&base, &dir.0, carry.clone(), &context, original.kind)?;
        let b = candidate.reproduce(&base, &dir.0, carry.clone(), &context, original.kind)?;
        let value = serde_json::to_value(a).unwrap();
        assert_eq!(value, serde_json::to_value(b).unwrap());
        let work = &original.work;
        let failure = original.kind.step(work.url.clone()).failure_line().unwrap();
        let trigger = replay::test_steps(&base(&original.path, false)?.inputs)?
            .pop()
            .unwrap();
        let witness = crate::failure_view::witness(plan, original.target).unwrap();
        let kind = match original.kind {
            exact_session::test_driver::Failure::Fetch(k) => format!("{k:?}"),
            _ => unreachable!(),
        };
        println!(
            "{}",
            json!([
                work.method,
                work.url,
                work.target,
                kind,
                detail,
                trigger,
                failure,
                replay::quote(&witness),
                value["test_contract"]
            ])
        );
        let bad = |_: &[walk::Input], _: bool| {
            Ok(replay::Reached {
                key: original.base ^ 1,
                inputs: vec![],
                checkpoint: String::new(),
            })
        };
        assert_eq!(
            original
                .reproduce(&bad, &dir.0, carry.clone(), &context, original.kind)
                .err()
                .unwrap(),
            candidate
                .reproduce(&bad, &dir.0, carry.clone(), &context, original.kind)
                .err()
                .unwrap()
        );
    }
    eprintln!("failure witnesses 5 contracts 5 mismatched keys");
    Ok(())
}

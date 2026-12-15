use crate::{child::Journal, replay, requests as r, urls::Projection, walk, world::World, Options};
use exact_core_engine::{Compiled, CoreEngine};
use serde_json::json;
#[allow(unused_imports, dead_code)]
mod k {
    include!("adapter/requests.rs");
    pub fn sorted(input: &[&str]) -> Vec<String> {
        let mut v = vec![];
        for x in input {
            insert(&mut v, x.to_string())
        }
        v
    }
}
pub fn run() {
    let mut v = vec!["z", "🍏", "a", "b", "ab", "", "a"];
    let got = k::sorted(&v);
    v.sort();
    v.dedup();
    assert_eq!(v, got);
    assert!(vfy::vfy_refused(false, false, true, true, 0, 0).unwrap());
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/session/verify/src/requests_tests.rs"
    ));
    assert!(tests.contains("fn failure_law("));
    for requests in [1, 8] {
        compare(requests, false).unwrap();
    }
    eprintln!("requests 2 fixtures 45 injections");
}
pub fn bench() {
    compare(1, true).unwrap()
}
fn compare(requests: usize, bench: bool) -> Result<(), String> {
    let dir = replay::Dir(replay::fresh()?);
    let app = dir.0.join("app.contract");
    let mut text = String::from("type Item = {\n  title: string,\n}\n\nsource load(id: string) -> Item:\n  url \"https://fixture.example/{id}\"\n\ncomponent Requests:\n");
    for n in 0..requests {
        text += &format!("  resource item{n} = load(\"{n}\") as shape Item else empty()\n");
    }
    text += "  view:\n    column:\n";
    for n in 0..requests {
        text += &format!("      text `${{failed(item{n})}}`\n");
    }
    std::fs::write(&app, text).map_err(|e| e.to_string())?;
    let compiled = Compiled::new(&app)?;
    let plan = compiled.plan();
    let projection = Projection::new(plan)?;
    let journal = Journal::default();
    let context = walk::Context::new("", &journal, &projection, plan);
    let opts = Options {
        depth: 0,
        budget: 1,
        seed: None,
        ..Options::default()
    };
    let make = || CoreEngine::compiled(&compiled, crate::SESSION);
    let ctx = context;
    let mut world = World::new(None);
    let result = walk::walk(&make, &mut world, &["/".into()], &ctx, &opts)?;
    let seen = &result.states[0];
    let released = walk::drive(&mut make()?, &mut world, &seen.path)??;
    if bench {
        use std::{hint::black_box, time::Instant};
        eprintln!(
            "requests inline_rust={} inline_k={} job_bytes=40",
            std::mem::size_of::<r::Checks>(),
            std::mem::size_of::<k::Checks>()
        );
        let mut measure = |laser: bool| {
            let start = Instant::now();
            for _ in 0..16 {
                if laser {
                    let mut got = k::Checks::default();
                    got.check(seen, &released, &make, &mut world, &ctx, None);
                    black_box(got);
                } else {
                    let mut want = r::Checks::default();
                    want.check(seen, &released, &make, &mut world, &ctx, None);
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
            println!("requests {r} {k} {}", measure(false));
        }
        return Ok(());
    }
    let mut want = r::Checks::default();
    let mut got = k::Checks::default();
    want.check(seen, &released, &make, &mut world, &ctx, None);
    got.check(seen, &released, &make, &mut world, &ctx, None);
    for calls in [false, true] {
        let read = |_: &[walk::Input], _: bool| Err("unexpected replay".to_string());
        let a = want.claim(
            &result,
            &read,
            &dir.0,
            exact_session::built_carrier(),
            &ctx,
            calls,
        );
        let b = got.claim(
            &result,
            &read,
            &dir.0,
            exact_session::built_carrier(),
            &ctx,
            calls,
        );
        assert_eq!(
            serde_json::to_value(&a).unwrap(),
            serde_json::to_value(&b).unwrap()
        );
        if !calls {
            println!("{}", json!([requests, a.detail()]));
        }
    }
    Ok(())
}

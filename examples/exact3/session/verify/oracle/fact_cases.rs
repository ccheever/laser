use crate::{
    child::Journal, facts as r, replay, urls::Projection, walk, world::World, Options, Seed,
};
use exact_core_engine::{Compiled, CoreEngine};
use exact_session_verify_api::{Claim, Fact};
use serde_json::json;
#[allow(dead_code)]
mod k {
    include!(concat!(env!("VFY_BUILD"), "/k_facts.rs"));
}
pub fn run() {
    check().unwrap()
}
fn check() -> Result<(), String> {
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/session/verify/tests/footprints_and_certify.rs"
    ));
    let app = tests
        .split("let step_dir = dir.join")
        .nth(1)
        .unwrap()
        .split("r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    let dir = replay::Dir(replay::fresh()?);
    let path = dir.0.join("app.contract");
    std::fs::write(&path, app).unwrap();
    let (_file, _expanded) = crate::verification_program(&dir.0).unwrap();
    let compiled = Compiled::for_verification(&path)?;
    let plan = compiled.plan();
    let projection = Projection::new(plan)?;
    let journal = Journal::default();
    let ctx = walk::Context::new("", &journal, &projection, plan);
    let make = || CoreEngine::compiled(&compiled, crate::SESSION);
    let opts = Options {
        depth: 2,
        budget: 8,
        ..Options::default()
    };
    let mut walked = walk::walk(&make, &mut World::new(None), &["/".into()], &ctx, &opts)?;
    let replay = |_: &[walk::Input], _: bool| Err("probe refusal".into());

    let compare = |w: &walk::Walk, number: u32, url: &str, seed: Option<Seed>| {
        let opts = Options {
            seed,
            ..Options::default()
        };
        let outcomes = || {
            [Fact::Urls, Fact::Requests, Fact::SingleResults]
                .map(|f| Claim::unknown(f, "x".into(), "y".into()))
        };
        let a = r::claims(
            w,
            &[r::Route {
                name: "index".into(),
                url: url.into(),
                number,
            }],
            &replay,
            &opts,
            outcomes(),
        );
        let b = k::claims(
            w,
            &[k::Route {
                name: "index".into(),
                url: url.into(),
                number,
            }],
            &replay,
            &opts,
            outcomes(),
        );
        assert_eq!(json!(a), json!(b));
        a
    };
    let a = compare(&walked, 1, "/", None);
    let controls: usize = walked
        .states
        .iter()
        .map(|s| s.observed.controls.len())
        .sum();
    for (tag, count, index) in [(6, walked.walked.events, 0), (15, controls as u64, 1)] {
        println!(
            "{}",
            json!([tag, count, walked.states.len(), a[index].detail()])
        );
    }
    compare(&walked, 99, "/", Some(Seed::OmitsFact));
    walked.refused.push(("/gone".into(), "bad".into()));
    compare(&walked, 99, "/gone", None);
    walked.scene_limits.push("check".into());
    walked
        .declined
        .push((walked.states[0].path.clone(), "bad".into()));
    compare(&walked, 1, "/", None);
    walked.states[0].observed.unread = Some("unread".into());
    compare(&walked, 99, "/", None);
    let mut path = walked.states[0].path.clone();
    path.push(walk::Input::Back);
    walked.panicked.push((path, "crash".into()));
    walked.states[0].observed.controls[0].name = "　".into();
    compare(&walked, 99, "/other", Some(Seed::Misplaced));
    for i in 0..3 {
        let proof = || match i {
            0 => contract::check_app_termination(plan, &dir.0),
            1 => contract::check_app_termination_omitting_bindings(plan, &dir.0),
            _ => contract::check_app_termination_without_entry_maps(plan, &dir.0),
        };
        assert_eq!(
            json!(r::termination(proof(), &dir.0, None)),
            json!(k::termination(proof(), &dir.0, None))
        );
    }
    Ok(())
}
pub fn bench() {
    use std::{hint::black_box, time::Instant};
    let path = [
        walk::Input::Open("/".into()),
        walk::Input::Press(2),
        walk::Input::Scroll(0),
        walk::Input::Back,
    ];
    let a = r::joined(&path);
    let b = k::joined(&path);
    assert_eq!(a, b);
    eprintln!(
        "facts path_capacity={} k_capacity={} control_job=40",
        a.capacity(),
        b.capacity()
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..8192 {
            black_box(if laser {
                k::joined(black_box(&path))
            } else {
                r::joined(black_box(&path))
            });
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("facts {r} {k} {}", measure(false));
    }
}

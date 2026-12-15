mod lib_cases;
mod walk_cases;
mod url_cases;
mod served_cases;
mod fact_cases;
mod admit;
mod author;
mod calls;
mod http;
mod ordering;
mod outcomes;
mod property_cases;
use crate::{child::Journal, replay as original, walk::Input};
use serde_json::json;
#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("VFY_BUILD"), "/k_replay.rs"));
}

fn steps(text: &str, emit: bool) {
    let items = [text.to_owned()];
    let want = original::test_steps(&items);
    let quote = original::quote(text);
    assert_eq!(k::test_steps(&items), want);
    assert_eq!(k::quote(text), quote);
    if emit {
        println!("{}", json!([text, true, true, quote]));
        println!(
            "{}",
            json!([
                text,
                false,
                want.is_ok(),
                want.map(|mut v| v.pop().unwrap()).unwrap_or_else(|s| s)
            ])
        );
    }
}

fn replay() {
    for s in [
        "",
        "back",
        "back ",
        "open",
        "open ",
        "open /",
        "open /🍏\n\t",
        "press",
        "press ",
        "press node",
        "press node ",
        "press node 2",
        "press \"x\"",
        "clock +",
        "clock +2",
        "clock -1",
        "deliver",
        "\0\u{1f}\r\\\u{8}\u{c}",
    ] {
        steps(s, true);
    }
    let mut state = 54321u64;
    for i in 0..1_000_000 {
        let mut text = [
            "open ",
            "press ",
            "press node ",
            "",
            "clock +",
            "back",
            "open",
            "press node",
        ][i % 8]
            .to_string();
        for _ in 0..i % 29 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let n = (state >> 32) as u32;
            text.push(
                char::from_u32(if n & 1 == 0 {
                    (n >> 1) % 128
                } else {
                    n % 0x110000
                })
                .unwrap_or('💡'),
            );
        }
        steps(&text, false);
    }
    for (i, x) in [390.0, 844.0, 17.0].into_iter().enumerate() {
        assert_eq!(vfy::vfy_viewport(i as u32).unwrap(), x);
    }
    let app = std::path::Path::new(env!("RUST_TREE")).join("apps/notes");
    let journal = Journal::default();
    let inputs = [Input::Open("/".into())];
    for (panics, refuse) in [(false, false), (false, true), (true, false)] {
        let reader = |_: &exact_session::client::Client| {
            if refuse {
                Err("refused read".to_string())
            } else {
                Ok(())
            }
        };
        let take = |v: original::Reached| (v.key, v.checkpoint, v.inputs);
        let want = original::replay(
            &app,
            exact_session::built_carrier(),
            (&inputs, panics),
            ("", &journal),
            None,
            reader,
        )
        .map(take);
        let got = k::replay(
            &app,
            exact_session::built_carrier(),
            (&inputs, panics),
            ("", &journal),
            None,
            reader,
        )
        .map(take);
        assert_eq!(got, want);
        assert_eq!(want.is_err(), refuse || panics, "{want:?}");
    }
    eprintln!("steps 1000000 sessions 3");
}
pub fn run() {
    match std::env::args().nth(1).unwrap().as_str() {
        "replay" => replay(),
        "call_ordering" => ordering::run(),
        "results" => outcomes::run(),
        "properties" => property_cases::run(),
        "lib" => lib_cases::run(),
        "walk" => walk_cases::run(),
        "urls" => url_cases::run(),
        "served" => served_cases::run(),
        "facts" => fact_cases::run(),
        "authored" => author::run(),
        "failure_replay" => admit::run(),
        "requests" => http::run(),
        "call_failures" => calls::run(),
        "bench" => bench(),
        _ => panic!(),
    }
}

fn bench() {
    calls::bench();
    lib_cases::bench();
    walk_cases::bench();
    url_cases::bench();
    served_cases::bench();
    fact_cases::bench();
    property_cases::bench();
    outcomes::bench();
    ordering::bench();
    author::bench();
    admit::bench();
    http::bench();
    use std::{hint::black_box, time::Instant};
    let items: Vec<String> = [
        "open /",
        "press card",
        "back",
        "clock +10",
        "open /🍏",
        "press next",
    ]
    .into_iter()
    .cycle()
    .take(60)
    .map(str::to_owned)
    .collect();
    let a = original::test_steps(&items).unwrap();
    let b = k::test_steps(&items).unwrap();
    assert_eq!(a, b);
    let cap = |v: &Vec<String>| v.iter().map(String::capacity).sum::<usize>();
    eprintln!(
        "steps rust_capacity={} k_capacity={} drive_job=16",
        cap(&a),
        cap(&b)
    );
    let measure = |laser: bool| {
        let start = Instant::now();
        for _ in 0..2048 {
            black_box(if laser {
                k::test_steps(black_box(&items))
            } else {
                original::test_steps(black_box(&items))
            })
            .unwrap();
        }
        start.elapsed().as_nanos()
    };
    black_box((measure(true), measure(false)));
    for i in 0..21 {
        let a = measure(i % 2 == 1);
        let b = measure(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("steps {r} {k} {}", measure(false));
    }
}

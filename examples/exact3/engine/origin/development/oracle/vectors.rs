// A Cargo example in a private copy of the unmodified crate.
use exact_engine_api::{Answered, Engine, Question};
use exact_engine_origin::{Collecting, Origin};
use exact_engine_origin_development::Development;
use exact_origin_state::Draws;
use std::fmt::Write;
use std::fs;

include!("fixtures.inc");

fn origin() -> Origin {
    Origin {
        app_id: "dev.exact.notes".into(),
        epoch: 1,
        draws: Draws::Live(Box::new(|| [1; 16])),
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for b in bytes {
        write!(&mut s, "{b:02x}").unwrap();
    }
    s
}

fn pair(name: &str, a: &[u8], b: &[u8], accepted: bool) {
    println!("pair\t{name}\t{}\t{}\t{accepted}", hex(a), hex(b));
}

fn main() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.contract");
    fs::write(&path, NOTES).unwrap();
    let app = contract::compile_path_collection_mapped(&path).unwrap();
    let mut engine = Collecting::compiled(&app, 7, origin()).unwrap();
    engine.open("/").unwrap();
    let running = engine
        .engine()
        .read_development(|plan, _| Ok(plan.encode()))
        .unwrap();
    let Ok(Answered::Node(Some(column))) = engine.sync(Question::Find {
        test_id: "column".into(),
    }) else {
        panic!("missing column")
    };
    for (name, source) in [
        ("notes", NOTES.into()),
        ("changed", NOTES.replace("opacity=0.5", "opacity=0.25")),
    ] {
        fs::write(&path, source).unwrap();
        let app = contract::compile_path_collection_mapped(&path).unwrap();
        let again = Collecting::running_plan(&app.envelope).unwrap().encode();
        let answer = engine.style_trace(column, "opacity");
        pair(name, &running, &again, answer.is_ok());
        println!("answer\t{name}\t{answer:?}");
    }

    for (i, (a, b)) in [
        ("", ""),
        ("", "x"),
        ("x", ""),
        ("x", "x"),
        ("x", "y"),
        ("x", "xy"),
        ("xy", "x"),
    ]
    .iter()
    .enumerate()
    {
        pair(&format!("edge{i}"), a.as_bytes(), b.as_bytes(), a == b);
    }
    let mut seed = 0x781afb29u32;
    for i in 0..24 {
        let a: Vec<u8> = (0..i * 3 + 1)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect();
        let mut b = a.clone();
        let j = match i % 4 {
            0 => 0,
            1 => a.len() - 1,
            _ => seed as usize % a.len(),
        };
        if i % 4 != 3 {
            b[j] ^= 1;
        }
        pair(&format!("random{i}"), &a, &b, a == b);
    }
}

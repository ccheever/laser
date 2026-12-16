use exact_location::{Kind, Param, Place, Presentation, Reason, Route, Routes};
use serde::Deserialize;
use std::hint::black_box;
use std::time::Instant;
mod k {
    include!(env!("LOC_BINDINGS"));
}

// Workloads and timing rule, fixed before measuring (research.md, round four):
// each workload is 20,000 calls per sample; a round times Rust and K once
// each in alternating order; 11 rounds; results are compared before timing.
// The control times Rust in both slots to show the noise of the slot order.
const CALLS: usize = 20000;
const ROUNDS: usize = 11;

fn pair(name: &str, rust: &mut dyn FnMut(usize) -> usize, k: &mut dyn FnMut(usize) -> usize) {
    let mut ratios = Vec::new();
    for round in 0..ROUNDS {
        let mut ns = [0u128; 2];
        let mut sums = [0usize; 2];
        for slot in 0..2 {
            let i = (round + slot) % 2;
            let start = Instant::now();
            for j in 0..CALLS {
                sums[i] += if i == 0 { rust(j) } else { k(j) };
            }
            ns[i] = start.elapsed().as_nanos();
        }
        assert_eq!(sums[0], sums[1]);
        println!("{name} round {round} {CALLS} first={} Rust_ns={} K_ns={} sum={}",
            if round % 2 == 0 { "Rust" } else { "K" }, ns[0], ns[1], sums[0]);
        ratios.push(ns[1] as f64 / ns[0] as f64);
    }
    ratios.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{name} K/Rust median={:.3} min={:.3} max={:.3}", ratios[ROUNDS / 2], ratios[0], ratios[ROUNDS - 1]);
}

const ID: &[Param] = &[Param { name: "id", kind: Kind::Uint, required: true }];
const QUERY: &[Param] = &[
    Param { name: "q", kind: Kind::Text, required: false },
    Param { name: "sort", kind: Kind::Enum(&["new", "old"]), required: false },
];
const X: &[Param] = &[Param { name: "x", kind: Kind::Text, required: true }];
fn row<'a>(name: &'a str, pattern: &'a str, params: &'a [Param<'a>], places: &'a [Place<'a>],
           outlets: &'a [&'a str], parent: Option<&'a str>, presentation: Presentation) -> Route<'a> {
    Route { name, pattern, params, places, contexts: &[], default_context: None, outlets, parent, presentation }
}
// The same table in the adapter's frame (bridge.rs config), built once:
// Rust keeps the frame between calls and K rebuilds the index per request.
const FRAME: &[u8] = b"home|/||M|||side||0\nnotes|/notes/:id|id:1:1|M|||||0\nsearch|/search|q:0:0,sort:5:0:new+old|M,C|||||0\npanel|/panel/:x|x:0:1|side||||home|1";
const NAMES: [&str; 12] = ["Table", "Syntax", "Escape", "Utf8", "UnknownRoute", "UnknownParameter",
    "Duplicate", "Missing", "Type", "Placement", "Limit", "limit"];

fn rust_reason(s: &str) -> usize {
    match Reason::deserialize(serde::de::value::StrDeserializer::<serde::de::value::Error>::new(s)) {
        Ok(r) => r as usize,
        Err(e) => 100 + e.to_string().len(),
    }
}
fn k_reason(mem: &mut [u32], s: &str) -> usize {
    let p = k::loc_call(mem, 94, s.as_bytes(), b"", b"").unwrap() as usize;
    assert!(p != 0 && mem[1] == 0 && mem[2] == 0);
    if mem[p + 1] == 0 { mem[p + 2] as usize } else { 100 + mem[p] as usize - 1 }
}

fn main() {
    let inputs = [
        "https://example.org/a/../notes/42?sort=desc#section 1",
        "myapp:///posts/42",
        "/docs/é/%2E./index#α",
        "/a/..//b?a='&b=2",
    ];
    let mut mem = vec![0u32; 2048];
    for s in inputs {
        let expected = exact_location::location_of(s);
        let p = k::loc_run(&mut mem, 3, s.as_bytes(), b"", b"").unwrap() as usize;
        assert_eq!(&mem[1..3], &[0, 0]);
        assert!(mem[p + 1..][..mem[p] as usize]
            .iter()
            .copied()
            .eq(expected.bytes().map(u32::from)));
        println!("location_of K used {} scratch bytes", mem[0] * 4);
    }
    let rows = [
        row("home", "/", &[], &[Place::Main], &["side"], None, Presentation::Column),
        row("notes", "/notes/:id", ID, &[Place::Main], &[], None, Presentation::Column),
        row("search", "/search", QUERY, &[Place::Main, Place::Context], &[], None, Presentation::Column),
        row("panel", "/panel/:x", X, &[Place::Outlet("side")], &[], Some("home"), Presentation::Modal),
    ];
    assert!(Routes::new(&rows).is_ok());
    // Operation 66 answers the checked table's row list, or zero with a refusal.
    let h = k::loc_call(&mut mem, 66, b"", b"", FRAME).unwrap();
    assert!(h != 0 && mem[1] == 0 && mem[2] == 0, "K refused the frame: {:?}", &mem[..5]);
    println!("Routes::new K used {} scratch bytes", mem[0] * 4);
    for s in NAMES {
        assert_eq!(rust_reason(s), k_reason(&mut mem, s), "{s}");
    }
    println!("Reason deserialize K used {} scratch bytes", mem[0] * 4);
    let mut kmem = vec![0u32; 2048];
    let km = std::cell::RefCell::new(&mut kmem);

    pair("location_of",
        &mut |j| black_box(exact_location::location_of(black_box(inputs[j % 4]))).len(),
        &mut |j| {
            let m = &mut **km.borrow_mut();
            let s = black_box(inputs[j % 4]);
            let p = k::loc_run(black_box(&mut *m), 3, s.as_bytes(), b"", b"").unwrap() as usize;
            assert!(p != 0 && m[1] == 0 && m[2] == 0);
            black_box(m[p]) as usize
        });
    pair("control location_of Rust/Rust",
        &mut |j| black_box(exact_location::location_of(black_box(inputs[j % 4]))).len(),
        &mut |j| black_box(exact_location::location_of(black_box(inputs[j % 4]))).len());
    pair("Routes::new",
        &mut |_| black_box(Routes::new(black_box(&rows))).is_ok() as usize,
        &mut |_| {
            let m = &mut **km.borrow_mut();
            let h = k::loc_call(black_box(&mut *m), 66, b"", b"", black_box(FRAME)).unwrap();
            (h != 0 && m[1] == 0 && m[2] == 0) as usize
        });
    pair("Reason deserialize",
        &mut |j| rust_reason(black_box(NAMES[j % 12])),
        &mut |j| k_reason(&mut **km.borrow_mut(), black_box(NAMES[j % 12])));
}

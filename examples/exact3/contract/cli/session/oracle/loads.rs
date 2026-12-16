// Compile the original cache alongside the exact staged adapter. Separate
// processes let both audit sequences report even if one adapter aborts.
#![allow(dead_code)]
extern crate self as session_bindings;
include!(concat!(env!("TMPDIR"), "/abi/session.rs"));
include!(concat!(env!("TMPDIR"), "/fixtures.rs"));
include!(concat!(env!("TMPDIR"), "/load_modules.rs"));

fn main() {
    let case = std::env::args().nth(1).unwrap();
    let mut rust = original::SessionCache::default();
    let mut port = adapted::SessionCache::default();
    let mut r = rust.file_load();
    let mut k = port.file_load();
    let mut wrong = 0;
    let mut steps = 0;
    macro_rules! read {
        ($r:expr,$k:expr,$id:expr) => {{
            let id = $id;
            let path = std::path::PathBuf::from(format!("/w/f{id}.contract"));
            let src = if id % 2 == 0 { OVERLAY_A } else { OVERLAY_B };
            let expected = rust.parse_unit(&mut $r, &path, src, id).ok().unwrap();
            let actual = port.parse_unit(&mut $k, &path, src, id).ok().unwrap();
            let a = rust.stats();
            let b = port.stats();
            let same = expected.0 == actual.0
                && expected.1.bound == actual.1.bound
                && expected.1.members_bound == actual.1.members_bound
                && expected.1.called == actual.1.called
                && expected.1.sources == actual.1.sources;
            let counts = (a.file_hits, a.file_misses) == (b.file_hits, b.file_misses);
            if !same || !counts {
                eprintln!("{case} step {steps} file {id}: same unit {same}, Rust {a:?}, K {b:?}");
                wrong += 1;
            }
            steps += 1;
        }};
    }
    for i in 0..1024 {
        read!(r, k, i);
    }
    let (mut ra, mut ka) = (rust.file_load(), port.file_load());
    match case.as_str() {
        "clear" | "switch" | "wrong" => read!(ra, ka, 5000),
        "panic" => read!(ra, ka, 1023),
        _ => unreachable!(),
    }
    let (mut rb, mut kb) = (rust.file_load(), port.file_load());
    read!(rb, kb, 5001);
    if case == "clear" {
        rust.clear();
        port.clear();
    }
    read!(ra, ka, 0);
    if case == "clear" || case == "switch" {
        read!(rb, kb, 1);
        read!(ra, ka, 2);
        read!(rb, kb, 3);
        for i in 0..64 {
            read!(ra, ka, 7000 + i);
            read!(rb, kb, 8000 + i);
            read!(ra, ka, 4 + 2 * i);
            read!(rb, kb, 5 + 2 * i);
        }
    }
    if case == "wrong" {
        read!(ra, ka, 1);
    }
    assert_eq!(wrong, 0);
    println!("{case} {steps} matching reads");
}

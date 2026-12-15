use exact_data_seam::*;
use std::fmt::Write;

fn lit(s: impl AsRef<[u8]>) -> String {
    let mut t = String::from("b\"");
    for &c in s.as_ref() {
        match c {
            32..=126 if c != 34 && c != 92 => t.push(c as char),
            _ => write!(t, "\\x{c:02x}").unwrap(),
        }
    }
    t + "\""
}

mod entries;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("entries")=>return entries::entries(),
        Some("scale")=>return entries::scale(),
        _=>{}
    }
    if std::env::args().len()>1 {return fetch::dag()}
    for n in [0_u64,1,4294967294,4294967295,4294967296,u64::MAX] {
        println!("seam_table_size({n})=={}", u32::try_from(n).is_ok_and(|v|v!=u32::MAX));
    }
    requests::harvest();
    requests::process_work();
    requests::vocab();
    boundary::harvest();
    boundary::network();
    boundary::codecs();
    state::harvest();
    state::access();
    state::defaults();
    state::dispatch();
    session::harvest();
    session::audit();
    fetch::deep();
    fetch::harvest();
    fetch::project();
    fetch::preload();
    drawing::harvest();
    let tests = include_str!(concat!(
        env!("RUST_TREE"),
        "/data/seam/src/request_tests.rs"
    ));
    let section = tests
        .split("fn preload_names_follow")
        .nth(1)
        .unwrap()
        .split("#[test]")
        .next()
        .unwrap();
    let mut cases: Vec<_> = section
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|s| !s.starts_with("https:"))
        .map(|s| s.replace("\\n", "\n"))
        .collect();
    assert_eq!(cases.len(), 11);
    let mut seed = 42u32;
    for n in 0..32 {
        let mut name = String::from("k");
        for _ in 0..n {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            name.push((32 + seed % 95) as u8 as char);
        }
        cases.push(name);
    }
    for name in cases {
        let result = Request::get("https://example.test").preload(&name);
        let ok = result.is_ok();
        let call = format!("seam_request_http_set_preload(name: {},edit dst: buf.as_mut_slice())", lit(&name));
        match result {
            Ok(q) => bytes(call, q.preload.unwrap().as_bytes()),
            Err(_) => println!("{call}==SEAM_NONE"),
        }
        println!("seam_request_http_preload({})=={ok}", lit(name));
    }
}

#[path = "request.rs"]
mod requests;
#[path = "adapter/wire.rs"]
mod wire;
fn bytes(call: String, expected: &[u8]) {
    println!(
        "{call}=={} and gr_eq(a: buf.as_slice().take({}),b: {})",
        expected.len(),
        expected.len(),
        lit(expected)
    );
}
mod boundary;
mod drawing;
mod fetch;
mod session;
mod state;
#[path = "adapter/values.rs"]
mod values;

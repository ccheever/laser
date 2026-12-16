// Child of bindings in a benchmark-only checkout. Use the pinned typed
// deserializer and the same per-overlay edge map as Sources::call_arms.
use super::*;
use serde::Deserialize;
use std::hint::black_box;
use std::path::PathBuf;
include!("symbol_types.rs");
include!("member_walk.rs");

fn digest_point(hash: u64, path: &[u8], line: u32, col: u32) -> u64 {
    let id = (u64::from(line) << 32) | u64::from(col);
    path.iter().fold(hash.rotate_left(7) ^ id, |h, b| {
        h.wrapping_mul(31) ^ u64::from(*b)
    })
}

fn rust_edges(json: &str, lookups: usize, mut hash: u64) -> u64 {
    let Symbols { definitions, references } = serde_json::from_str(json).unwrap();
    let callees: BTreeMap<_, _> = references.into_iter()
        .filter(|r| r.kind == "fn")
        .map(|r| (r.site, r.to))
        .collect();
    for _ in 0..lookups {
        let site = Location { file: black_box("/fixture/app.contract").into(), line: 7, col: 15 };
        let target = &definitions[callees[&site]];
        let path = target.file.clone();
        hash = digest_point(hash, path.to_str().unwrap().as_bytes(), target.line, target.col);
    }
    hash
}

fn k_edges(json: &str, lookups: usize, mut hash: u64) -> u64 {
    for _ in 0..lookups {
        let mut text = vec![0; json.len()];
        let mut coords = [0; 3];
        let n = crate::web_k::web_bindings_symbol(
            json.as_bytes(), black_box(b"/fixture/app.contract"), 7, 15, &mut text, &mut coords,
        ).unwrap();
        let start = coords[0] as usize;
        let path = std::str::from_utf8(&text[start..start + usize::try_from(n).unwrap()]).unwrap();
        hash = digest_point(hash, path.as_bytes(), coords[1], coords[2]);
    }
    hash
}

#[test]
fn compare_provider_batch() {
    let use_k = std::env::var("CONSTANT_SAMPLE").unwrap() == "k";
    let n: usize = std::env::var("CONSTANT_REPEATS").unwrap().parse().unwrap();
    let lookups: usize = std::env::var("EDGE_READS").unwrap().parse().unwrap();
    let mut digest = 37u64;
    let elapsed = if lookups == 0 {
        let raw = contract::compile(&format!(include_str!("bindings_window.txt"), virtualized=true)).unwrap();
        let plan = Plan::new(&raw);
        let first = std::time::Instant::now();
        for _ in 0..n {
            let ids = if use_k { member_reached(black_box(&plan)) }
                      else { crate::active::reached(black_box(&plan)) };
            digest = digest.rotate_left(7) ^ ids.len() as u64;
            for id in ids { digest = digest.wrapping_mul(31) ^ u64::from(id) }
        }
        first.elapsed()
    } else {
        let json = include_str!("bindings_symbols.json");
        let run = if use_k { k_edges } else { rust_edges };
        let first = std::time::Instant::now();
        for _ in 0..n { digest = run(black_box(json), lookups, digest) }
        first.elapsed()
    };
    println!("CONSTANT_RESULT {} {} {}", elapsed.as_nanos(), digest, n * lookups.max(1));
}

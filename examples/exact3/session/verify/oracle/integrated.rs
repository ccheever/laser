// Optimized stock and adapted verifier in one binary. Both see the
// same compiled dependencies, fixture paths, carrier and walk bounds.
use exact_session_verify as stock;
use serde_json::{json, Value};
use std::{path::Path, time::Instant};
use vfy_overlay as laser;

fn check(app: &Path, k: bool) -> (u128, Value) {
    let carrier = exact_session::built_carrier();
    let (elapsed, mut value) = if k {
        let options = laser::Options {
            depth: 2,
            budget: 8,
            ..Default::default()
        };
        let start = Instant::now();
        let receipt = laser::verify(app, &options, carrier, None).unwrap();
        (start.elapsed().as_nanos(), json!(receipt))
    } else {
        let options = stock::Options {
            depth: 2,
            budget: 8,
            ..Default::default()
        };
        let start = Instant::now();
        let receipt = stock::verify(app, &options, carrier, None).unwrap();
        (start.elapsed().as_nanos(), json!(receipt))
    };
    for group in ["claims", "properties"] {
        for claim in value[group].as_array_mut().into_iter().flatten() {
            if let Some(ms) = claim.pointer_mut("/evidence/walk/elapsed_ms") {
                *ms = json!(null);
            }
        }
    }
    (elapsed, value)
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    for (name, path) in [
        ("integrated_hello", "apps/hello"),
        (
            "integrated_routes",
            "session/verify/tests/apps/url-round-trip",
        ),
    ] {
        let app = Path::new(env!("RUST_TREE")).join(path);
        if mode == "rust" || mode == "k" {
            std::hint::black_box(check(&app, mode == "k"));
            continue;
        }
        let expected = check(&app, false).1;
        let sample = |k| {
            let (n, r) = check(&app, k);
            assert_eq!(r, expected, "{name}");
            n
        };
        sample(true);
        if mode == "bench" {
            for i in 0..21 {
                let a = sample(i % 2 == 1);
                let b = sample(i % 2 == 0);
                let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
                println!("{name} {r} {k} {}", sample(false));
            }
        }
    }
}

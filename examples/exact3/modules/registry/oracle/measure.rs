#![allow(dead_code, unused_imports)]
use exact_module_registry::*;
use exact_module_schema::*;
use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;
#[path = "capture/rows.rs"]
mod rows;
use rows::{Loan, Take};
#[path = "capture/k.rs"]
mod k;
mod candidate {
    use super::*;
    // BRIDGE
}

fn fixture(msg: String) -> PublicReleaseRecord {
    PublicReleaseRecord {
        app_id: "app".into(),
        release_compat_id: "compat".into(),
        toolchain_digest: "A".repeat(64),
        artifact_digests: BTreeMap::from([("bin".into(), "hash".into())]),
        diagnostics: vec![msg],
    }
}

fn sample(r: &PublicReleaseRecord, use_k: bool, n: usize) -> u128 {
    let call = if use_k {
        candidate::sanitize_public_release_record
    } else {
        sanitize_public_release_record
    };
    let start = Instant::now();
    for _ in 0..n {
        black_box(call(black_box(r.clone()), "/build", "node", "alice"));
    }
    start.elapsed().as_nanos()
}

fn grammar() {
    let alphabet = [
        "", "a", "b", "ab", "<host>", "\r\n", "\0", "/", "🌱", "\u{0085}", "\u{3000}", "\u{200b}",
        "\"", "\\", "\t",
    ];
    let mut seed = 0x7a53_c1b3u32;
    let mut token = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        alphabet[(seed as usize) % alphabet.len()]
    };
    let mut ok = 0;
    let mut total = 0;
    let mut invalid = 0;
    for i in 0..1_000_000usize {
        total += 1;
        let msg: String = (0..i % 17).map(|_| token()).collect();
        let (a, b, c) = (token(), token(), token());
        let r = fixture(msg.clone());
        let rust = sanitize_public_release_record(r.clone(), a, b, c);
        let actual = candidate::sanitize_public_release_record(r, a, b, c);
        assert_eq!(actual, rust, "{i}: {msg:?} {a:?} {b:?} {c:?}");
        let len = if i % 4096 == 0 {
            64
        } else if i % 2 == 0 {
            i % 64
        } else {
            65 + i % 32
        };
        let digest = "x".repeat(len);
        let expected = build_toolchain_manifest(&msg, &digest);
        let mut dst = [0; 4096];
        let n = k::mr_manifest(msg.as_bytes(), digest.as_bytes(), &mut dst).unwrap();
        match expected {
            Err(e) => {
                assert_eq!(n, -3 - e.len() as i64, "{i}: {msg:?}, {len}");
                assert_eq!(&dst[..e.len()], e.as_bytes());
            }
            Ok(m) => {
                ok += 1;
                let entries: Vec<_> = m
                    .packages
                    .values()
                    .map(|p| {
                        (
                            &p.package_id,
                            &p.version,
                            p.tier as u32,
                            p.wave as u32,
                            &p.toolchain_uri,
                        )
                    })
                    .collect();
                let want = (&m.toolchain_version, &m.toolchain_digest, entries).ms_bytes();
                assert_eq!(n, want.len() as i64, "{i}: {msg:?}, {len}");
                assert_eq!(want, &dst[..n as usize]);
            }
        }
    }
    for b in 128..=255 {
        invalid += 1;
        let mut dst = [0; 128];
        assert_eq!(k::mr_manifest(&[b], b"", &mut dst).unwrap(), -2);
    }
    println!(
        "{}",
        serde_json::json!({"sanitize":total,"manifest_ok":ok,"manifest_errors":total-ok,"invalid_utf8":invalid})
    );
}

include!("codec.inc");
include!("codec_gen.inc");
fn main() {
    if std::env::args().nth(1).as_deref() == Some("codec") {
        return codec_run();
    }
    if std::env::args().nth(1).as_deref() == Some("grammar") {
        return grammar();
    }
    let r = fixture("alice on node at /build/alpha\n".repeat(8));
    assert_eq!(
        candidate::sanitize_public_release_record(r.clone(), "/build", "node", "alice"),
        sanitize_public_release_record(r.clone(), "/build", "node", "alice")
    );
    let n = 5000;
    sample(&r, false, 100);
    sample(&r, true, 100);
    for i in 0..7 {
        let first = sample(&r, i % 2 != 0, n);
        let second = sample(&r, i % 2 == 0, n);
        let (rust, k) = if i % 2 == 0 {
            (first, second)
        } else {
            (second, first)
        };
        println!("{rust} {k} {}", sample(&r, false, n));
    }
}

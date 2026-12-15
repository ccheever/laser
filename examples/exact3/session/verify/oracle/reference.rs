use exact_core_engine::CanonicalCore;
use exact_session_verify::canonical::CanonicalState;
use std::hint::black_box;
use std::time::Instant;

#[path = "adapter/project.rs"]
mod adapter;

fn rust(bytes: Vec<u8>, key: Option<&[u8]>, force: bool) -> (Vec<u8>, [u8; 32]) {
    let core = CanonicalCore {
        bytes,
        opaque: vec![],
        boundary_violations: vec![],
        work_items: 1,
        work_bytes: 0,
    };
    let state = CanonicalState::from_core(core, key, force);
    assert_eq!(state.work_bytes, state.bytes.len());
    (state.bytes, state.digest)
}

fn measure(k: bool) -> u128 {
    let block = [0x81; 4096];
    let key = [0x92; 33];
    let f = if k { adapter::projected } else { rust };
    let start = Instant::now();
    for _ in 0..4096 {
        black_box(f(black_box(&block).to_vec(), Some(black_box(&key)), false));
    }
    start.elapsed().as_nanos()
}

// Carry the SHA state across 2^32 without a multi-gigabyte allocation.
fn wide() {
    use sha2::{Digest, Sha256};
    let mut sha = Sha256::new();
    let page = vec![0xa7; 1 << 20];
    let total = (1u64 << 32) + 7;
    let mut offset = 0;
    let mut words = [0; 8];
    let mut digest = [0; 32];
    while offset < total {
        let chunk = &page[..(total - offset).min(page.len() as u64) as usize];
        sha.update(chunk);
        let status =
            vfy::vfy_hash_page(&mut words, chunk, offset, total, false, &mut digest).unwrap();
        offset += chunk.len() as u64;
        assert_eq!(status, if offset == total { 2 } else { 1 });
    }
    assert_eq!(digest[..], sha.finalize()[..]);
    println!(
        "{offset} bytes, SHA-256 {}",
        digest
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    );
}

fn challenge() {
    let core = vec![7, 8, 9];
    let key = Some(&b"k"[..]);
    let mut expected = rust(core.clone(), key, false);
    match std::env::var("VFY_CORRUPT").as_deref() {
        Ok("bytes") => expected.0[0] ^= 1,
        Ok("digest") => expected.1[0] ^= 1,
        Err(_) => (),
        _ => unreachable!(),
    }
    assert_eq!(
        adapter::projected(core, key, false),
        expected,
        "adapter did not forward K output"
    );
}

mod bench;
fn main() {
    let mode = std::env::args().nth(1);
    if mode.as_deref() == Some("wide") {
        return wide();
    }
    if mode.as_deref() == Some("challenge") {
        return challenge();
    }
    if mode.as_deref() == Some("bench") {
        bench::bench();
        return;
    }
    let mut seed = 0x1271a695u32;
    let mut byte = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as u8
    };
    for n in [0, 1, 2, 7, 46, 54, 55, 56, 63, 64, 119, 120, 255] {
        let core: Vec<u8> = (0..n).map(|_| byte()).collect();
        for len in [None, Some(0), Some(1), Some(8), Some(256)] {
            let key = len.map(|m| (0..m).map(|_| byte()).collect::<Vec<u8>>());
            for force in [false, true] {
                let (bytes, digest) = rust(core.clone(), key.as_deref(), force);
                assert_eq!(
                    adapter::projected(core.clone(), key.as_deref(), force),
                    (bytes.clone(), digest)
                );
                assert_eq!(
                    adapter::paged(core.clone(), key.as_deref(), force, 64),
                    (bytes.clone(), digest),
                    "paged projection"
                );
                println!("{}", serde_json::json!([core, key, force, bytes, digest]));
            }
        }
    }
}

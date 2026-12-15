use super::{adapter, black_box, rust, CanonicalState, Instant};
use exact_session_verify::canonical::{self, ExactStateIndex as Original};
use std::path::Path;
include!("adapter/index.rs");
include!("adapter/inventory.rs");

fn insert(k: bool, report: bool) -> (u64, u64) {
    let mut original = Original::default();
    let mut index = ExactStateIndex::default();
    let mut first = [7; 256];
    for i in 0..128 {
        first[0] = i % 64;
        let project = if k { adapter::projected } else { rust };
        let (bytes, digest) = project(black_box(&first).to_vec(), Some(&[42; 8]), false);
        let state = CanonicalState {
            work_bytes: bytes.len(),
            bytes,
            digest,
            opaque: vec![],
            boundary_violations: vec![],
            work_items: 1,
        };
        let seen = if k {
            index.lookup_or_insert(state, i as usize)
        } else {
            original.lookup_or_insert(state, i as usize)
        };
        assert_eq!(seen, (i >= 64).then_some((i % 64) as usize));
    }
    if report {
        eprintln!("index_inline_rust={} index_inline_adapter={} k_index_buffers={} k_retained_payload_capacity={}",
            std::mem::size_of_val(&original), std::mem::size_of_val(&index),
            4*(index.links.capacity()+index.heads.capacity()+index.hashes.capacity())+
            index.store.capacity()*std::mem::size_of::<(usize,CanonicalState)>(),
            index.store.iter().map(|s|s.1.bytes.capacity()).sum::<usize>());
    }
    if k {
        (index.merges(), index.collisions())
    } else {
        (original.merges(), original.collisions())
    }
}

fn measure(section: &str, k: bool) -> u128 {
    if section == "projection" {
        return super::measure(k);
    }
    let source = "#[cfg(test)]\nmod t {\nstatic A: u8;\n}\npub static ABC_9: u8;\n".repeat(128);
    let start = Instant::now();
    if section == "index" {
        for _ in 0..128 {
            assert_eq!(black_box(insert(k, false)), (64, 0));
        }
    } else {
        let scan = if k {
            scan_rust_statics_in_source
        } else {
            canonical::scan_rust_statics_in_source
        };
        for _ in 0..256 {
            let found = scan("bench.rs", black_box(&source));
            assert_eq!(black_box(found).len(), 128);
        }
    }
    start.elapsed().as_nanos()
}

pub fn bench() {
    assert_eq!(insert(true, true), insert(false, false));
    for k in [false, true] {
        let project = if k { adapter::projected } else { rust };
        let (data, _) = project(vec![0x81; 4096], Some(&[0x92; 33]), false);
        eprintln!(
            "projection_k={k} bytes={} capacity={}",
            data.len(),
            data.capacity()
        );
    }
    for name in ["projection", "index", "scan"] {
        for k in [false, true] {
            black_box(measure(name, k));
        }
        for i in 0..21 {
            let first = measure(name, i % 2 == 1);
            let second = measure(name, i % 2 == 0);
            let (r, k) = if i % 2 == 0 {
                (first, second)
            } else {
                (second, first)
            };
            println!("{name} {r} {k} {}", measure(name, false));
        }
    }
}

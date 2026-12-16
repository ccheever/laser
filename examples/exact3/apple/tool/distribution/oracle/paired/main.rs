include!(concat!(env!("DIST_LIB"), "/abi/distribution.rs"));
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, hint::black_box, time::Instant};

#[derive(Serialize)]
struct Blob {
    sha256: [u8; 32],
    bytes: u64,
}

fn rust(name: &str, plan: &[u8], ibc: &[u8], exls: &[u8]) -> Vec<u8> {
    let blob = |bytes: &[u8]| Blob {
        sha256: Sha256::digest(bytes).into(),
        bytes: bytes.len() as u64,
    };
    let mut map = BTreeMap::from([(name, blob(plan))]);
    map.insert("app.ibc", blob(ibc));
    map.insert("launch.exls", blob(exls));
    serde_json::to_vec(&map).unwrap()
}

mod generate;
mod recipes;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("generate") {
        return generate::run();
    }
    let sample = |k: bool| {
        let name = black_box("hello.plan");
        let data = black_box(&[42u8; 4096]);
        if k {
            let mut buf = vec![0; 512];
            let n = ffi::at_delivery_record(
                true,
                true,
                true,
                name.as_bytes(),
                data,
                b"IBC2-payload",
                b"EXLS-bytes",
                &mut buf,
            )
            .unwrap();
            assert!(n > 0);
            buf.truncate(n as usize);
            buf
        } else {
            rust(name, data, b"IBC2-payload", b"EXLS-bytes")
        }
    };
    if let Some(arm) = std::env::args().nth(1) {
        assert!(matches!(arm.as_str(), "rust" | "k"));
        let expected = sample(arm == "k");
        for _ in 0..1000 {
            assert_eq!(black_box(sample(arm == "k")), expected);
        }
        return;
    }
    let expected = sample(false);
    assert_eq!(sample(true), expected);
    let measure = |k| {
        let start = Instant::now();
        for _ in 0..1000 {
            assert_eq!(black_box(sample(k)), expected);
        }
        start.elapsed().as_nanos()
    };
    let mut pairs = vec![];
    let mut noise = vec![];
    for i in 0..9 {
        let mut row = [0; 2];
        for j in 0..2 {
            let k = (i + j) % 2;
            row[k] = measure(k == 1);
        }
        pairs.push(row);
        noise.push([measure(false), measure(false)]);
    }
    println!(
        "{}",
        serde_json::json!({"name":"three assets with 4 KiB plan","calls_per_arm":1000,
        "rust_rust_ns":noise,"rust_k_ns":pairs,"output_bytes":expected.len(),"rust_capacity":expected.capacity(),
        "k_capacity":sample(true).capacity()})
    );
}

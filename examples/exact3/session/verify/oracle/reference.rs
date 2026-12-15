use exact_core_engine::CanonicalCore;
use exact_session_verify::canonical::CanonicalState;
use std::hint::black_box;
use std::time::Instant;

#[path = "adapter/project.rs"]
mod adapter;

fn rust(bytes: Vec<u8>, key: Option<&[u8]>, force: bool) -> (Vec<u8>, [u8;32]) {
    let core = CanonicalCore {
        bytes, opaque: vec![], boundary_violations: vec![], work_items: 1, work_bytes: 0,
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

fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        for k in [false, true] {
            black_box(measure(k));
        }
        for i in 0..21 {
            let first = measure(i % 2 == 1);
            let second = measure(i % 2 == 0);
            let (r,k) = if i % 2 == 0 { (first,second) } else { (second,first) };
            println!("{r} {k} {}", measure(false));
        }
        return;
    }
    let mut seed = 0x1271a695u32;
    let mut byte = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as u8
    };
    for n in [0,1,2,7,46,54,55,56,63,64,119,120,255] {
        let core: Vec<u8> = (0..n).map(|_| byte()).collect();
        for len in [None,Some(0),Some(1),Some(8),Some(256)] {
            let key = len.map(|m| (0..m).map(|_| byte()).collect::<Vec<u8>>());
            for force in [false,true] {
                let (bytes,digest) = rust(core.clone(),key.as_deref(),force);
                assert_eq!(adapter::projected(core.clone(),key.as_deref(),force), (bytes.clone(),digest));
                println!("{}",serde_json::json!([core,key,force,bytes,digest]));
            }
        }
    }
}

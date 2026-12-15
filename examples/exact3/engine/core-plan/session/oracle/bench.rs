use std::{hint::black_box, time::Instant};

struct State {
    open_modals: Vec<String>,
}
struct Session {
    state: Option<State>,
}
include!(concat!(env!("OUT_DIR"), "/methods.rs"));
#[allow(dead_code, unused_imports)]
mod native {
    include!(concat!(env!("OUT_DIR"), "/session.rs"));
}

fn mix(hash: &mut u64, word: u64) {
    *hash = hash.rotate_left(7) ^ word;
}

fn main() {
    let keys: Vec<_> = (0..53).map(|n| format!("díalog-🙂-{n}")).collect();
    let mut seed = 45763u32;
    let inputs: Vec<_> = (0..100000)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 30 == 0, keys[seed as usize % keys.len()].as_str())
        })
        .collect();
    let mut hash = 0;
    if std::env::args().nth(1).unwrap() == "rust" {
        let mut s = Session {
            state: Some(State {
                open_modals: Vec::new(),
            }),
        };
        let start = Instant::now();
        for &(close, id) in &inputs {
            if close {
                mix(&mut hash, black_box(&mut s).close_modal(id) as u64);
            } else {
                black_box(&mut s).open_modal(id);
            }
        }
        for name in s.open_modals().unwrap() {
            mix(&mut hash, name.len() as u64);
            for &b in name.as_bytes() {
                mix(&mut hash, b.into());
            }
        }
        println!("{} {}", start.elapsed().as_nanos(), hash);
    } else {
        let mut s = native::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        let mut msg = [0; 10];
        msg[1..4].copy_from_slice(&[1, 1, u32::MAX as u64]);
        assert_eq!(s.send(0, 0, &[], &[], &mut msg).unwrap(), 0);
        let start = Instant::now();
        for &(close, id) in &inputs {
            let op = if close { 7 } else { 6 };
            assert_eq!(
                black_box(&mut s)
                    .send(0, op, id.as_bytes(), &[], &mut msg)
                    .unwrap(),
                0
            );
            if close {
                mix(&mut hash, msg[0]);
            }
        }
        for i in 0.. {
            msg[0] = i;
            msg[1] = 0;
            assert_eq!(s.send(0, 8, &[], &[], &mut msg).unwrap(), 0);
            if i == msg[0] {
                break;
            }
            let n = (msg[2] >> 32) as usize;
            assert!(n <= 56);
            mix(&mut hash, n as u64);
            for j in 0..n {
                mix(&mut hash, (msg[3 + j / 8] >> ((j % 8) * 8)) & 255);
            }
        }
        println!("{} {}", start.elapsed().as_nanos(), hash);
    }
}

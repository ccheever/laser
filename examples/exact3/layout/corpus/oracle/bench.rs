#[allow(dead_code)]
mod stock {
    include!(env!("LC_GEOMETRY"));
}
mod k {
    include!(env!("LC_BINDING"));
}
use k as lc;
#[allow(dead_code)]
#[path = "adapter/geometry.rs"]
mod adapted;
use std::{hint::black_box, time::Instant};

fn main() {
    const N: usize = 64;
    const ROUNDS: u64 = 12000;
    let rect = [0, 0, 128, 128];
    let line = [0, 0, 64, 64];
    let mut frame = stock::Frame::new(rect, [2, 2], Some(rect));
    frame.text = Some(vec![line; 2]);
    let frames = vec![Some(frame); N];
    let other = frames.clone();
    let mut packed = adapted::Frame::new(rect, [2, 2], Some(rect));
    packed.text = Some(vec![line; 2]);
    let forwarded = vec![Some(packed); N];
    let forwarded_other = forwarded.clone();
    let mut tape = vec![N as i32];
    for i in 0..N {
        tape.push(7);
        tape.extend(rect);
        tape.extend([2, 2]);
        tape.extend(rect);
        tape.extend([(1 + N * 17 + i * 8) as i32, 2, 0, 0, 0, 0]);
    }
    for _ in 0..N * 2 {
        tape.extend(line);
    }
    let second = tape.clone();
    let mut result = [0; 8];
    let mode = std::env::args().nth(1).unwrap();
    let mut sample = || -> u64 {
        if mode == "adapter" {
            let r = adapted::compare_all(black_box(&forwarded), black_box(&forwarded_other));
            return u64::from(r.difference.is_none()) + r.unpublished as u64;
        }
        if mode == "rust" || mode == "control" {
            let r = stock::compare_all(black_box(&frames), black_box(&other));
            return u64::from(r.difference.is_none()) + r.unpublished as u64;
        }
        assert_eq!(
            k::lc_geometry_compare_all(black_box(&tape), black_box(&second), &mut result),
            Ok(0)
        );
        u64::from(result[1] == 0) + result[5] as u64
    };
    for _ in 0..1000 {
        assert_eq!(sample(), 1);
    }
    let start = Instant::now();
    let checksum: u64 = (0..ROUNDS).map(|_| sample()).sum();
    let ns = start.elapsed().as_nanos();
    assert_eq!(checksum, ROUNDS);
    println!("{ns} {checksum}");
}

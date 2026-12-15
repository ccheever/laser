#![allow(dead_code)]
use std::hint::black_box;
use std::time::Instant;
mod mirror;
mod rc_native {
    include!("abi/storage.rs");
}
mod adapted;
const ROWS: usize = 256;
const FRAMES: u32 = 500;

// Compact Rust for this contiguous stream. The only live range starts
// at zero. No sorting is needed by any arm for this trace.
#[inline(never)]
fn compact(data: &mut [u8], run: &mut u64, index: u32, value: &[u8; 4]) -> u64 {
    let offset = 4 * index as usize;
    data[offset..offset + 4].copy_from_slice(value);
    let end = index + 1;
    assert!(index <= *run as u32);
    *run = (*run).max(u64::from(end));
    4
}

macro_rules! public {
    ($owner:ty) => {{
        let mut m = <$owner>::new(&[0; 4]);
        m.reserve(ROWS as u32);
        let mut sum = 0u64;
        for frame in 0..FRAMES {
            for i in 0..ROWS as u32 {
                sum += m.set(i, &black_box(frame + i).to_le_bytes());
            }
            m.drain(|start, data| sum += observe(start, data));
        }
        sum
    }};
}

fn observe(start: u32, data: &[u8]) -> u64 {
    let bytes = black_box(data);
    u64::from(start)
        + bytes.len() as u64
        + u64::from(u32::from_le_bytes(bytes[4..8].try_into().unwrap()))
        + u64::from(u32::from_le_bytes(
            bytes[bytes.len() - 4..].try_into().unwrap(),
        ))
}
fn measure(arm: usize) -> u64 {
    match arm {
        0 | 4 => public!(mirror::Mirror),
        3 => public!(adapted::Mirror),
        _ => {
            let mut data = [0; ROWS * 4];
            let mut runs = [0u64; 2];
            let mut fill = [0; 4];
            let mut m = rc_native::RcMirror::default();
            if arm == 2 {
                m = rc_native::rc_mirror_new(1, &[0; 4], &mut fill).unwrap();
                rc_native::rc_mirror_prepare(&mut m, &mut data, &fill, ROWS as u32, 0, false)
                    .unwrap();
            }
            let mut sum = 0;
            for frame in 0..FRAMES {
                if arm == 1 {
                    runs[0] = 0;
                    for i in 0..ROWS as u32 {
                        sum += compact(
                            &mut data,
                            &mut runs[0],
                            i,
                            &black_box(frame + i).to_le_bytes(),
                        );
                    }
                    sum += observe(0, &data[..runs[0] as usize * 4]);
                } else {
                    for i in 0..ROWS as u32 {
                        let size = rc_native::rc_mirror_set(
                            &mut m,
                            &mut data,
                            &mut runs,
                            &fill,
                            i,
                            &black_box(frame + i).to_le_bytes(),
                        )
                        .unwrap();
                        sum += u64::try_from(size).unwrap();
                    }
                    let n = rc_native::rc_mirror_drain(&mut m, &mut runs).unwrap();
                    for &run in &runs[..n as usize] {
                        let span = rc_native::rc_mirror_upload(&m, run).unwrap();
                        sum += observe(
                            (span >> 32) as u32,
                            &data[(span >> 32) as usize * 4..span as u32 as usize * 4],
                        );
                    }
                    assert!(rc_native::rc_mirror_uploaded(&mut m).unwrap());
                }
            }
            sum
        }
    }
}

fn main() {
    eprintln!("mirror contiguous order writes: 500 frames of 256 records, 1024 payload bytes, stock={} K_descriptor={} adapted={}", size_of::<mirror::Mirror>(),size_of::<rc_native::RcMirror>(),size_of::<adapted::Mirror>());
    let expected = measure(0);
    println!("round,first,shipping_ns,compact_ns,k_ns,integrated_ns,control_ns,checksum");
    for r in 0..24 {
        let mut times = [0; 5];
        for j in 0..5 {
            let arm = (j + r) % 5;
            let start = Instant::now();
            let value = measure(black_box(arm));
            times[arm] = start.elapsed().as_nanos();
            assert_eq!(expected, value);
        }
        if r >= 3 {
            println!(
                "{},{},{},{},{},{},{},{}",
                r - 3,
                r % 5,
                times[0],
                times[1],
                times[2],
                times[3],
                times[4],
                expected
            );
        }
    }
}

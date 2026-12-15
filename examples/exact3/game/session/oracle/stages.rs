use exact_game_session::PlayerSettings;
use session_k::ffi;
use std::mem::{size_of, size_of_val};
use std::{hint::black_box, time::Instant};

mod stock {
    use super::{black_box, size_of};
    include!("stock.rs");
    pub fn run() -> (u64, usize) {
        let mut sum = Sum::default();
        let mut hash = 0u64;
        let mut peak = 0;
        for i in 0..30000 {
            sum.add(black_box(if i % 3 == 0 { -3.25 } else { 1.75 }));
            sum.product(black_box(0.3), black_box(0.1));
            let line = sum.step(1.);
            hash = hash
                .wrapping_mul(31)
                .wrapping_add(line as u64)
                .wrapping_add(sum.grid() as u64);
            peak = peak.max(sum.low.capacity());
        }
        (hash, peak * 8 + size_of::<Sum>())
    }
}
mod projected {
    use super::{black_box, size_of};
    include!("projected_travel.rs");
    pub fn run() -> (u64, usize) {
        let mut sum = Sum::default();
        let mut hash = 0u64;
        let mut peak = 0;
        for i in 0..30000 {
            sum.add(black_box(if i % 3 == 0 { -3.25 } else { 1.75 }));
            sum.product(black_box(0.3), black_box(0.1));
            peak = peak.max(sum.terms.capacity() + sum.values().len() + 3);
            let line = sum.step(1.);
            hash = hash
                .wrapping_mul(31)
                .wrapping_add(line as u64)
                .wrapping_add(sum.grid() as u64);
        }
        (hash, peak * 8 + size_of::<Sum>())
    }
}
fn settings<const K: bool>(src: &[u8]) -> u64 {
    let mut hash = 0u64;
    for _ in 0..12000 {
        let b = black_box(src);
        let encoded = if K {
            let h = ffi::gs_settings_header(b).unwrap();
            assert_eq!((h.present, h.error), (0, 0));
            let mut rows = vec![0; b.len() / 10 * 2];
            let table = ffi::gs_decode_volumes(b, &h, &mut rows).unwrap();
            assert_eq!(table.error, 0);
            rows.truncate(table.count as usize * 2);
            let mut dst = vec![0; ffi::gs_settings_size(0, table.count).unwrap() as usize];
            let n = ffi::gs_encode_settings(&mut dst, 0, &[], &rows).unwrap();
            assert_eq!(n as usize, dst.len());
            dst
        } else {
            PlayerSettings::decode(b).unwrap().encode()
        };
        assert_eq!(encoded, b);
        hash = hash
            .wrapping_mul(31)
            .wrapping_add(black_box(encoded)[18] as u64);
    }
    hash
}
fn main() {
    let mut initial = PlayerSettings::new(None);
    for i in 0..24 {
        initial.set_volume(509 + i * 17, (i * 31) as u16).unwrap();
    }
    let bytes = initial.encode();
    println!("work,round,stock_ns,k_ns,control_ns,checksum,stock_bytes,k_bytes");
    for op in ["travel", "volumes"] {
        for round in 0..17 {
            let mut arms = [(0, 0, 0); 3];
            for offset in 0..3 {
                let arm = (round + offset) % 3;
                let now = Instant::now();
                let (hash, size) = match (op, arm) {
                    ("travel", 1) => projected::run(),
                    ("travel", _) => stock::run(),
                    (_, 1) => (
                        settings::<true>(&bytes),
                        bytes.len() + bytes.len() / 10 * 16,
                    ),
                    _ => (
                        settings::<false>(&bytes),
                        bytes.len()
                            + size_of_val(PlayerSettings::decode(&bytes).unwrap().volumes()),
                    ),
                };
                arms[arm] = (now.elapsed().as_nanos(), black_box(hash), size);
            }
            assert!(arms.iter().all(|x| x.1 == arms[0].1));
            if round >= 2 {
                println!(
                    "{op},{},{},{},{},{},{},{}",
                    round - 2,
                    arms[0].0,
                    arms[1].0,
                    arms[2].0,
                    arms[0].1,
                    arms[0].2,
                    arms[1].2
                );
            }
        }
    }
}

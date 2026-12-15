use exact_core_data::polls::{Entry, Samples};
use exact_plan::{TypesId, Value};
use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("CD_ABI"));
}
fn sample(use_k: bool) -> (u128, u64) {
    let mut s = Samples {
        entries: vec![Entry {
            resource: 3,
            ty: TypesId(0),
            period: 10.25,
            next_ms: 0.,
            seq: 1,
            marker: None,
            value: Value::NONE,
        }],
    };
    let mut sum = 0u64;
    let start = Instant::now();
    for i in 0..200_000u32 {
        let t = black_box(i as f64);
        let done = black_box(t + (i % 79) as f64);
        let cutoff = black_box(t + 4.);
        let index = black_box(0);
        if use_k {
            if let Some(e) = s.entries.get_mut(index) {
                e.next_ms = f64::from_bits(
                    k::cd_beat_after(t.to_bits(), e.period.to_bits(), done.max(cutoff).to_bits())
                        .unwrap(),
                );
            }
        } else {
            s.reschedule_live(index, t, done, cutoff);
        }
        sum = sum.wrapping_add(black_box(s.entries[0].next_ms).to_bits());
    }
    (start.elapsed().as_nanos(), sum)
}
fn main() {
    println!("round,rust_ns,k_ns,repeat_ns,checksum,entry_bytes");
    let expected = sample(false).1;
    assert_eq!(sample(true).1, expected);
    for i in 0..15 {
        let mut row = [0; 3];
        for j in 0..3 {
            let index = (i + j) % 3;
            let (t, sum) = sample(index == 1);
            assert_eq!(sum, expected);
            row[index] = t;
        }
        println!(
            "{i},{},{},{},{expected},{}",
            row[0],
            row[1],
            row[2],
            std::mem::size_of::<Entry>()
        );
    }
}

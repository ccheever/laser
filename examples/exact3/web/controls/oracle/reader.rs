mod text {
    include!(env!("CONTROL_READER"));
}
use std::hint::black_box;
use std::time::Instant;
use text::Reader;

fn unpack(n: u64) -> Reader {
    match n & 255 {
        0 => Reader::Single,
        1 => Reader::Multi((n >> 8) as usize),
        2 => Reader::Either((n >> 8) as usize),
        3 => Reader::Absent,
        4 => Reader::Mixed,
        _ => unreachable!(),
    }
}
fn pack(r: Reader) -> u64 {
    match r {
        Reader::Single => 0,
        Reader::Multi(i) => (i as u64) << 8 | 1,
        Reader::Either(i) => (i as u64) << 8 | 2,
        Reader::Absent => 3,
        Reader::Mixed => 4,
    }
}
fn main() {
    let mut values = vec![0, 3, 4];
    let mut seed = 1172u32;
    for i in [0, 1, 2, u32::MAX].into_iter().chain((0..3).map(|_| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    })) {
        values.extend([(i as u64) << 8 | 1, (i as u64) << 8 | 2]);
    }
    for i in [1u64 << 31, 1 << 32, (1 << 32) + 1, (1 << 56) - 1] {
        values.extend([i << 8 | 1, i << 8 | 2]);
    }
    let mut cases = Vec::new();
    for &a in &values {
        for &b in &values {
            let answer = unpack(a).join(unpack(b));
            cases.push((a, b, pack(answer)));
            if !cfg!(bench) {
                println!(
                    "{a}\t{b}\t{}\t{}",
                    pack(answer),
                    answer.input().unwrap_or_else(|| "-".into())
                );
            }
        }
    }
    #[cfg(bench)]
    benchmark(&cases);
}
#[cfg(bench)]
mod k {
    include!(env!("BINDINGS"));
}
#[cfg(bench)]
fn benchmark(cases: &[(u64, u64, u64)]) {
    let run = |kind: u32| {
        let start = Instant::now();
        for _ in 0..2000 {
            for &(a, b, want) in black_box(cases) {
                let got = if kind == 1 {
                    k::ffi::web_control_reader_join(a, b).unwrap()
                } else {
                    pack(unpack(a).join(unpack(b)))
                };
                assert_eq!(black_box(got), want);
            }
        }
        start.elapsed().as_nanos()
    };
    eprintln!(
        "calls={} input_bytes={} reader_bytes={}",
        cases.len() * 2000,
        std::mem::size_of_val(cases),
        std::mem::size_of::<Reader>()
    );
    for i in 0..24 {
        let mut times = [0; 3];
        for j in 0..3 {
            let at = if i % 2 == 0 { j } else { 2 - j };
            times[at] = run(at as u32);
        }
        if i >= 3 {
            println!("{} {} {}", times[0], times[1], times[2]);
        }
    }
}

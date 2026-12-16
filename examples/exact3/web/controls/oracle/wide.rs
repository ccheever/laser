// The compact ABI has a separate comparison. Exercise the actual adapter
// with every index bit, including the eight bits absent from packed data.
use std::{hint::black_box, time::Instant};
mod stock {
    include!(env!("CONTROL_READER"));
}
mod bindings {
    include!(env!("BINDINGS"));
}
use bindings::ffi as k;
include!(env!("CONTROL_WRITTEN"));
mod adapter {
    use super::{k, written};
    include!(env!("CONTROL_ADAPTER"));
}

fn convert(value: stock::Reader) -> adapter::Reader {
    use adapter::Reader as A;
    use stock::Reader as S;
    match value {
        S::Single => A::Single,
        S::Multi(i) => A::Multi(i),
        S::Either(i) => A::Either(i),
        S::Absent => A::Absent,
        S::Mixed => A::Mixed,
    }
}

fn main() {
    use stock::Reader::*;
    let mut values = vec![Single, Absent, Mixed];
    for i in [
        0,
        1,
        2,
        1 << 31,
        (1 << 32) - 1,
        1 << 32,
        (1 << 32) + 1,
        (1 << 56) - 1,
        1 << 56,
        1 << 63,
        usize::MAX - 1,
        usize::MAX,
    ] {
        values.extend([Multi(i), Either(i)]);
    }
    let mut rust = Vec::new();
    let mut laser = Vec::new();
    for &a in &values {
        for &b in &values {
            let answer = a.join(b);
            let result = convert(a).join(convert(b));
            assert!(result == convert(answer));
            assert_eq!(result.input(), answer.input());
            rust.push((a, b, answer));
            laser.push((convert(a), convert(b), result));
        }
    }
    if !cfg!(bench) {
        println!("{}", rust.len());
        return;
    }
    eprintln!(
        "calls={} rust_reader_bytes={} adapter_reader_bytes={}",
        rust.len() * 2000,
        std::mem::size_of::<stock::Reader>(),
        std::mem::size_of::<adapter::Reader>()
    );
    macro_rules! timed {
        ($jobs:expr) => {{
            let start = Instant::now();
            for _ in 0..2000 {
                for &(a, b, want) in black_box(&$jobs) {
                    assert!(black_box(a.join(b)) == want);
                }
            }
            start.elapsed().as_nanos()
        }};
    }
    for i in 0..24 {
        let mut ns = [0; 3];
        for j in 0..3 {
            let at = if i % 2 == 0 { j } else { 2 - j };
            ns[at] = if at == 1 { timed!(laser) } else { timed!(rust) };
        }
        if i >= 3 {
            println!("{} {} {}", ns[0], ns[1], ns[2]);
        }
    }
}

// Same projected fault layout for both variants. Successful inputs allocate
// nothing inside the measured loop. The input bytes are shared.
use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("K_ABI"));
}
const MAX_COUNT: usize = 1 << 26;
const MAX_DEPTH: usize = 64;
#[derive(Debug, PartialEq)]
enum RuntimeFault {
    BadArguments { detail: String },
}
include!(env!("READERS"));

fn trial<T>(f: fn(&[u8]) -> T, data: &[u8], n: usize) -> u128 {
    let t = Instant::now();
    for _ in 0..n {
        black_box(f(black_box(data)));
    }
    t.elapsed().as_nanos()
}

fn main() {
    let number = (-0.0f64).to_le_bytes();
    let mut frame = vec![6, 64, 0, 0, 0];
    for i in 0..32 {
        frame.push(0);
        frame.extend_from_slice(&(i as f64).to_le_bytes());
        frame.extend_from_slice(b"\x02\x05\0\0\0caf\xc3\xa9");
    }
    assert_eq!(stock::token(&number), Ok(1 << 63));
    assert_eq!(adapter::token(&number), stock::token(&number));
    for i in 0..=frame.len() {
        let b = &frame[..i];
        let reference = stock::validate_plan_list_bytes(b);
        assert_eq!(reference.is_ok(), i == frame.len());
        assert_eq!(adapter::walk(b), reference);
        assert_eq!(adapter::validate_plan_list_bytes(b), reference);
    }
    println!(
        "input_bytes number={} frame={} cursor_bytes={} read_result_bytes={}",
        number.len(),
        frame.len(),
        size_of::<&[u8]>(),
        size_of::<k::IbxRead>()
    );
    println!("workload,count,stock_ns,adapter_ns,whole_k_ns,stock_repeat_ns");
    for (kind, n) in [("number", 200000), ("frame", 2000)] {
        for r in 0..23 {
            let mut times = [0; 4];
            for i in 0..4 {
                let j = if r % 2 == 0 { i } else { 3 - i };
                times[j] = if kind == "number" {
                    trial(
                        if j == 1 || j == 2 {
                            adapter::token
                        } else {
                            stock::token
                        },
                        &number,
                        n,
                    )
                } else {
                    trial(
                        match j {
                            1 => adapter::walk,
                            2 => adapter::validate_plan_list_bytes,
                            _ => stock::validate_plan_list_bytes,
                        },
                        &frame,
                        n,
                    )
                }
            }
            if r >= 2 {
                println!(
                    "{kind},{n},{},{},{},{}",
                    times[0], times[1], times[2], times[3]
                );
            }
        }
    }
}

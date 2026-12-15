mod adapter;
include!(env!("REFERENCE"));
use std::{hint::black_box, time::Instant};

fn exercise(input: &[u8]) {
    if let Ok(s) = std::str::from_utf8(input) {
        assert_eq!(adapter::escape(s), escape(s), "{input:?}");
        let mut a = vec!["previous".to_owned()];
        let mut b = a.clone();
        adapter::record_region_link(&mut a, s);
        record_region_link(&mut b, s);
        assert_eq!(a, b, "{input:?}");
    } else {
        let mut buf = [0; 192];
        assert_eq!(adapter::raw::web_projection_escape(&mut buf,input), Ok(-2), "{input:?}");
        assert_eq!(adapter::raw::web_projection_record_region_link(&mut buf,input), Ok(-2), "{input:?}");
    }
}

fn main() {
    if std::env::args().nth(1).is_some() {
        let s = "Home & room <title> '가' \"🦀\"".repeat(32);
        let expected = escape(&s);
        assert_eq!(adapter::escape(&s), expected);
        println!("{{\"workload\":\"mixed-title\", \"calls_per_sample\":2000, \"input_bytes\":{}, \"output_bytes\":{}, \"rust_capacity\":{}, \"k_adapter_capacity\":{}, \"paired_ns\":[",
            s.len(), expected.len(), expected.capacity(), adapter::escape(&s).capacity());
        for round in 0..9 {
            let mut ns = [0;2];
            for i in [round%2, 1-round%2] {
                let f = [escape,adapter::escape][i];
                let start = Instant::now();
                for _ in 0..2000 {
                    let value = f(black_box(&s));
                    assert_eq!(black_box(value.as_bytes()),expected.as_bytes());
                }
                ns[i]=start.elapsed().as_nanos();
            }
            println!("{}[{},{}]",if round==0 {""} else {","},ns[0],ns[1]);
        }
        println!("]}}");
        return;
    }
    let mut seed = 1111u32;
    let mut byte = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as u8
    };
    let letters = b"/#<&>'\"/?a=\n\x00";
    let mut data = [0u8;32];
    let mut count = 0;
    for i in 0..1_000_000 {
        let n = i % 33;
        for c in &mut data[..n] {
            let b = byte();
            *c = if i%7==0 { b } else { letters[b as usize%letters.len()] };
        }
        exercise(&data[..n]);
        count+=1;
    }
    println!("{count}");
}

use std::hint::black_box;
use std::time::Instant;
include!(env!("ABI"));

fn emit(scoped: bool, journal: bool) -> String {
    let mut bytes = vec![0; 512];
    let n = web_derive_emit(scoped as u8, journal as u8, &mut bytes).unwrap();
    bytes.truncate(usize::try_from(n).unwrap());
    String::from_utf8(bytes).unwrap()
}

fn sample(f: fn(bool, bool) -> String) -> u128 {
    let start = Instant::now();
    for i in 0..10000 {
        black_box(f(i & 1 != 0, i & 2 != 0));
    }
    start.elapsed().as_nanos()
}

fn reference(a: bool, b: bool) -> String {
    derive::runtime(a, b).unwrap()
}

fn hex(text: &str) -> String {
    text.bytes().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let bench = std::env::args().any(|arg| arg == "bench");
    for a in [false, true] {
        for b in [false, true] {
            let rust = reference(a, b);
            assert_eq!(rust, emit(a, b));
            if !bench {
                println!("runtime\t{}\t{}\t{}", a as u8, b as u8, hex(&rust));
            }
        }
    }
    if !bench { leaf_cases(); field_cases(); graph::cases(); validators::cases(); }
    if bench {
        println!("derive-runtime,10000 calls per arm,ns,Rust,K");
        for i in 0..9 {
            let (r, k) = if i % 2 == 0 {
                (sample(reference), sample(emit))
            } else {
                let k = sample(emit);
                (sample(reference), k)
            };
            println!("{i},{r},{k}");
        }
    }
}

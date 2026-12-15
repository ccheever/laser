use std::hint::black_box;
use std::time::Instant;
mod k {
    include!(env!("LOC_BINDINGS"));
}
fn main() {
    let inputs = [
        "https://example.org/a/../notes/42?sort=desc#section 1",
        "myapp:///posts/42",
        "/docs/é/%2E./index#α",
        "/a/..//b?a='&b=2",
    ];
    let mut mem = vec![0u32; 2048];
    for s in inputs {
        let expected = exact_location::location_of(s);
        let p = k::loc_run(&mut mem, 3, s.as_bytes(), b"", b"").unwrap() as usize;
        assert_eq!(&mem[1..3], &[0, 0]);
        assert!(mem[p + 1..][..mem[p] as usize]
            .iter()
            .copied()
            .eq(expected.bytes().map(u32::from)));
        println!("K used {} scratch bytes", mem[0] * 4);
    }
    for round in 0..3 {
        let mut results = [0; 2];
        let mut sums = [0usize; 2];
        for slot in 0..2 {
            let i = (round + slot) % 2;
            let start = Instant::now();
            for j in 0..20000 {
                let s = black_box(inputs[j % 4]);
                if i == 0 {
                    sums[i] += black_box(exact_location::location_of(s)).len();
                } else {
                    let p = k::loc_run(black_box(&mut mem), 3, s.as_bytes(), b"", b"").unwrap()
                        as usize;
                    assert!(p != 0 && mem[1] == 0 && mem[2] == 0);
                    sums[i] += black_box(mem[p]) as usize;
                }
            }
            results[i] = start.elapsed().as_nanos();
        }
        assert_eq!(sums[0], sums[1]);
        println!(
            "location_of 20000 Rust_ns={} K_ns={} bytes={}",
            results[0], results[1], sums[0]
        );
    }
}

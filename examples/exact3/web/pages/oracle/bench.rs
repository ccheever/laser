include!(env!("VALID_ROOT"));
include!(env!("BINDINGS"));
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let mut state = 0xabcdeu32;
    let mut buf = [0u8; 63];
    let mut count = 0;
    for i in 0..1_000_000 {
        let n = i % 64;
        for v in &mut buf[..n] {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            *v = match i%4 {
                0 => (state >> 24) as u8,
                1 => (state >> 25) as u8,
                _ => b"_ABCxyz-0123456789"[(state as usize >> 16)%18],
            };
        }
        let b = &buf[..n];
        let expected = std::str::from_utf8(b).is_ok_and(valid_root);
        assert_eq!(ffi::web_pages_valid_root(b).unwrap(),expected,"{b:?}");
        count+=1;
    }
    println!("generated {count}");
    let inputs = ["", "guest-app", "body", "é", "_", "__x_98", "A", "7", "-id", "heading2", "nav-root-92831", "page:1"];
    for round in 0..11 {
        let mut totals = [0;2];
        let mut times = [0;2];
        for which in [round%2, 1-round%2] {
            let now = Instant::now();
            for _ in 0..25000 {
                for text in inputs {
                    let s = black_box(text);
                    totals[which] += if which==0 {
                        valid_root(s)
                    } else {
                        ffi::web_pages_valid_root(s.as_bytes()).unwrap()
                    } as u32;
                }
            }
            times[which] = now.elapsed().as_nanos();
        }
        assert_eq!(totals[0], totals[1]);
        println!("{} {} {}", times[0],times[1],totals[0]);
    }
}

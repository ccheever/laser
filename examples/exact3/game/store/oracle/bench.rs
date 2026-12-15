use exact_game_store::Rounded;
use std::hint::black_box;
use std::time::Instant;

mod native {
    include!(env!("STORE_BINDINGS"));
}

fn sample(k: bool) -> (u128, u64) {
    let start = Instant::now();
    let mut state = black_box(1183003u32);
    let mut sum = 0u64;
    for _ in 0..1_000_000 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let bits = black_box(state & 0xff7fffff);
        let compared = if k {
            let key = native::gs_rounded(bits).unwrap() as i32;
            assert_ne!(key, i32::MIN);
            key.cmp(&0)
        } else {
            let key = Rounded::new(f32::from_bits(bits));
            key.cmp(&Rounded::new(0.0))
        };
        sum += (black_box(compared) as i32 + 1) as u64;
    }
    (start.elapsed().as_nanos(), sum)
}

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    if mode != "pair" {
        println!("{:?}", sample(mode == "k"));
        return;
    }
    for i in 0..13 {
        let first = sample(i % 2 == 0);
        let second = sample(i % 2 != 0);
        let control = sample(false);
        assert_eq!(first.1, second.1);
        assert_eq!(first.1, control.1);
        let (rust, k) = if i % 2 == 0 {
            (second, first)
        } else {
            (first, second)
        };
        if i >= 2 {
            println!("{},{},{},{}", rust.0, k.0, control.0, rust.1);
        }
    }
}

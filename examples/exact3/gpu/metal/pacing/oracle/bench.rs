use std::hint::black_box;
mod k {
    include!("abi/gm_pacing.rs");
}

fn main() {
    let use_k = std::env::args().nth(1).unwrap() == "K";
    let inputs = [0x3f7fffff, 0x3f800000, 0x3fc00000, 0x40000000, 0x40000001, 0x7fc00000];
    let message = validate_latency(0.0).unwrap_err();
    let mut total = 0;
    let start = std::time::Instant::now();
    for _ in 0..200000 {
        for word in inputs {
            let bits = black_box(word);
            let x = f32::from_bits(bits);
            let result = if use_k {
                if k::gm_pacing_latency(bits).unwrap() {
                    Ok(x)
                } else {
                    Err(message.clone())
                }
            } else {
                validate_latency(x)
            };
            total += u32::from(black_box(result).is_ok());
        }
    }
    println!("{} {}", start.elapsed().as_nanos(), total);
}

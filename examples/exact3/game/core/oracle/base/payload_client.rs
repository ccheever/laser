#[allow(dead_code)]
mod k {
    include!(env!("PAYLOAD_ABI"));
}

fn main() {
    let fault = std::env::var("GC_PAYLOAD_CONTROL").unwrap_or_default();
    for seed in [0, 1, 0x80, 0xff] {
        let mut bytes = [0xffu8; 40];
        if fault != "skip" {
            assert!(k::gc_payload_trace(seed, &mut bytes).unwrap());
        }
        if fault == "replace" {
            bytes[21] ^= 1;
        }
        for byte in bytes {
            println!("{byte}");
        }
    }
}

use exact_logic_abi::{activate_request, bind_request, metadata_request};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    println!("0 - {}", hex(&metadata_request()));
    println!("2 - {}", hex(&activate_request()));
    let mut seed = 0x4abc_u32;
    for n in [0, 1, 2, 4, 8, 15, 16, 31, 32, 63, 64, 255, 256] {
        let data: Vec<_> = (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect();
        println!(
            "1 {} {}",
            if n == 0 { "-".into() } else { hex(&data) },
            hex(&bind_request(&data).unwrap())
        );
    }
}

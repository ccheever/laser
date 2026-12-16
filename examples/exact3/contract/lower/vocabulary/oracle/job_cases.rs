// The Rust expression supplies raw f64 bits. Its Display spelling is
// observable in the pixel grammar, where "-0" and "0" differ.
mod k {
    include!(env!("VOCAB_ABI"));
}

fn main() {
    let total: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut seed = 1086u64;
    let mut data = [0; 350];
    let fixed = [
        0.0,
        -0.0,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NAN,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::MAX,
        f64::MIN,
        65535.0,
        65536.0,
        0.125,
        1.5,
        42.0,
    ];
    let mut count = 0;
    for i in 0..total {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let number = match fixed.get(i as usize) {
            Some(&v) => v,
            None if i % 4 == 0 => f64::from_bits(seed),
            None if i % 4 == 1 => (seed >> 32) as f64 / 128.0,
            None => (seed >> 47) as f64,
        };
        let mut ids = [7, 0, 0, 5, 1, 0];
        let n = k::cl_dataset_numbers(&[number.to_bits()], 11, &mut ids, &mut data).unwrap();
        let want = number.to_string();
        assert_eq!(
            n as usize,
            want.len(),
            "length {i} {number:?} {:x}",
            number.to_bits()
        );
        assert_eq!(
            &data[..n as usize],
            want.as_bytes(),
            "text {i} {number:?} {:x}",
            number.to_bits()
        );
        assert_eq!(ids, [7, 0, 0, 5, 11, 11 + n], "ranges {i} {number:?}");
        count += 1;
    }
    println!("dataset_numbers {count}");
}

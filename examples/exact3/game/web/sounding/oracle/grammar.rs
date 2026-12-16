fn main() {
    let mut seed = 401u32;
    let mut total = 0;
    let mut bytes = [0; 96];
    let mut dst = [0; 48];
    for i in 0..1_000_000 {
        let len = i % 97;
        for b in &mut bytes[..len] {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *b = (seed >> 24) as u8;
        }
        let src = &bytes[..len];
        let digits: Vec<u8> = src.iter().copied().filter(u8::is_ascii_hexdigit).collect();
        let expected: Vec<u8> = digits
            .chunks(2)
            .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
            .collect();
        let n = k::sounding_banked(src, &mut dst).unwrap() as usize;
        assert_eq!(expected, &dst[..n], "case {i} source={src:?}");
        total += 1;
    }
    println!("{total}");
}

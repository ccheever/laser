// Exercise the same string-to-u64 conversion as Covered::moved.
// Keep the original text at the Rust boundary, including failed parses.
mod k {
    include!("abi/routes.rs");
}

fn main() {
    let mut x = 1209u64;
    let mut accepted = 0;
    let mut runs = 0;
    for i in 0..1_000_000 {
        runs += 1;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let s = match i % 10 {
            0 => format!("{x}"),
            1 => format!("+{x}"),
            2 => format!("000{x}"),
            3 => format!("-{x}"),
            4 => format!("{x}0"),
            5 => format!("{} ", x as u32),
            6 => format!("{}é", x as u16),
            7 => format!("{}", (1u128 << 64) + x as u128),
            8 => String::from_utf8_lossy(&x.to_le_bytes()).into_owned(),
            _ => format!("{}", x % 100000),
        };
        let outlet = x & 7 != 0;
        let expected = s.parse::<u64>().ok().filter(|_| outlet);
        let mut dst = [0];
        let got = k::ce_routes_key(s.as_bytes(), outlet, &mut dst).unwrap();
        assert_eq!(got.then_some(dst[0]), expected, "{i} {s:?}");
        accepted += usize::from(got);
    }
    println!("{runs} {accepted}");
}

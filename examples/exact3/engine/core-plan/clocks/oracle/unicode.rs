#[allow(dead_code, unused_imports)]
mod k {
    include!("abi/clocks.rs");
}

fn main() {
    let mut cases = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut input = [0; 4];
        let mut dst = [0; 12];
        for upper in [false, true] {
            let want: String = if upper {
                c.to_uppercase().collect()
            } else {
                c.to_lowercase().collect()
            };
            let n =
                k::cp_clocks_case(c.encode_utf8(&mut input).as_bytes(), upper, &mut dst).unwrap();
            assert_eq!(n, want.len() as i64, "{c:?} {upper}");
            assert_eq!(&dst[..n as usize], want.as_bytes(), "{c:?} {upper}");
            cases += 1;
        }
    }
    println!(
        "{cases} case mappings passed on Unicode {:?}",
        char::UNICODE_VERSION
    );
}

fn main() {
    let check = |s: &str| {
        let v = k::jv_array_index(s.as_bytes()).unwrap();
        assert_eq!(v.ok.then_some(v.value), exact_js_value::declared::array_index(s).map(|i| i as u64), "{s}");
    };
    for token in ["+1","-1","01","１",""," 1","0","1","18446744073709551615","18446744073709551616","4294967296"] {
        check(token);
    }
    let mut x = 905u64;
    for _ in 0..10000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        check(&x.to_string());
        check(&format!("0{x}"));
        check(&format!("{x}0"));
    }
    println!("30011 index comparisons");
}

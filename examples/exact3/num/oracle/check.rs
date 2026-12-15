fn main() {
    let mut seed = 0x355122817u64;
    let alphabet = b"09.8eE+-x1 ";
    for i in 0..10000 {
        let mut s = String::new();
        for _ in 0..i % 16 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            s.push(alphabet[(seed >> 32) as usize % alphabet.len()] as char);
        }
        assert_eq!(k::num_is_css_number(s.as_bytes()).unwrap(), exact_num::is_css_number(&s), "{s:?}");
    }
    println!("10000 CSS syntax comparisons passed");
}

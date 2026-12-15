// The driver appends the original private q function verbatim.
fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn main() {
    let mut seed = 71431_u32;
    let mut inputs = vec![String::new(), (0..=127).map(char::from).collect(), "🚆é中".into()];
    inputs.extend(include!("names.rs").iter().map(|s| s.to_string()));
    for n in 1..=16 {
        inputs.push((0..n).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 25) as u8 as char
        }).collect());
    }
    for input in inputs {
        let mut s = String::new();
        q(&input, &mut s);
        println!("{}\t{}", hex(&input), hex(&s));
    }
}

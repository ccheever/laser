use std::fmt::Write as _;
include!("original.rs");

fn hex(b: &[u8]) -> String {
    b.iter().map(|c| format!("{c:02x}")).collect()
}
fn main() {
    let mut items = vec![String::new(), (0..=127).map(char::from).collect(),
        "🔥\t\\\n\"é\r\u{7f}\u{80}".into()];
    let tests = include_str!("shared_derives.rs");
    for word in tests.split('"').skip(1).step_by(2) {
        if word.ends_with(".contract") {
            items.push(word.into());
        }
    }
    let mut seed = 0x63d5_u64;
    for i in 0..16 {
        items.push((0..i).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            char::from((seed >> 56) as u8)
        }).collect());
    }
    for s in items {
        println!("{}\t{}", hex(s.as_bytes()), hex(string(&s).as_bytes()));
    }
}

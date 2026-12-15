// Compiled with the original private functions, verbatim, in a scratch crate.
include!("reference.rs");
fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn main() {
    let mut words = vec!["".to_owned(), "x&<>\"'雪".into(), "a=b\0".into()];
    for line in include_str!("mode_pins.rs").lines() {
        if let Some((_, tail)) = line.split_once("-exact-mode=\"") {
            words.push(tail.split('"').next().unwrap().into());
        }
    }
    let mut seed = 0x5347u32;
    for _ in 0..12 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        words.push(format!("density={seed} &\""));
    }
    for word in words {
        println!("web_modes_attribute\tx{}\tx{}", hex(word.as_bytes()), hex(attribute(&word).as_bytes()));
    }
    println!("web_modes_attribute\txff\tn-2");
}

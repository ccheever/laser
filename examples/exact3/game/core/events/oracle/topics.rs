mod development {
    pub use exact_game_core::development::{DELIVERY, PREFIX};
    pub fn topic_reserved(topic: &str) -> bool {
        let answer = exact_game_core::development::topic_reserved(topic);
        let mut line = format!("{} ", u8::from(answer));
        for b in topic.bytes() {
            line.push_str(&format!("{b:02x}"));
        }
        println!("VECTOR {line}");
        answer
    }
}
mod delivery {
    use crate::development;
    include!("delivery.rs");
}

#[test]
fn boundaries() {
    for n in 0..=10 {
        development::topic_reserved(&development::PREFIX[..n]);
    }
    let mut x = 4321u32;
    for _ in 0..32 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut topic = format!("exact.dev/λ{x}").into_bytes();
        topic[x as usize % 10] = ((x >> 24) & 127) as u8;
        development::topic_reserved(std::str::from_utf8(&topic).unwrap());
    }
}

use exact_game_core::{data, Content};
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn main() {
    let source = Content::default();
    let mut random = 0x243f6a88u32;
    for len in [0, 1, 2, 3, 7, 8, 9, 15, 16, 17, 47, 127] {
        let bytes: Vec<u8> = (0..len).map(|_| {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            (random >> 24) as u8
        }).collect();
        source.add(bytes);
    }
    source.add(vec![0xff]);
    for value in [17u8, 29] {
        source.add(data::encode(&vec![value; 1024]));
    }
    source.each(|digest, bytes| println!("hash {digest} {}", hex(bytes)));
}

use exact_game_core::{
    data::{self, Reader, SavedField, Writer},
    Data, Player, Tick,
};
use std::collections::BTreeSet;

fn record<T: Data + SavedField + PartialEq>(value: T, word: u64, player: bool) {
    let mut shape = Writer::new();
    T::shape().encode(&mut shape);
    let bytes = data::encode(&value);
    let hex = bytes.iter().map(|x| format!("{x:02x}")).collect::<String>();
    for n in 0..=bytes.len() {
        let mut reader = Reader::new(&bytes[..n]);
        let at = match T::decode(&mut reader) {
            Ok(found) => {
                assert!(found == value);
                -1
            }
            Err(data::DecodeError::End { at }) => at as i64,
            _ => unreachable!(),
        };
        println!(
            "{player} {word} {} {} {hex} {n} {} {at}",
            shape.as_bytes()[0],
            T::INLINE,
            reader.position()
        );
    }
}

fn main() {
    std::fs::write("rust.wgsl", exact_game_core::TRACK_WGSL).unwrap();
    let mut values = BTreeSet::from([0, 1, 255, 256, u32::MAX as u64, 1 << 32, 1 << 63, u64::MAX]);
    for event in exact_game_drift::script() {
        values.insert(event.at.0);
        values.insert(event.player.0.into());
    }
    for arg in std::env::args().skip(1) {
        values.insert(arg.parse().unwrap());
    }
    let mut seed = 0x5a17_u64;
    for _ in 0..16 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        values.insert(seed);
    }
    for word in values {
        record(Tick(word), word, false);
    }
    for byte in 0..=255 {
        record(Player(byte), byte as u64, true);
    }
}

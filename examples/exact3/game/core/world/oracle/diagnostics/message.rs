#[path = "message_abi/message.rs"]
mod k;
use exact_game_core::{ScratchMismatch, Tick};
use std::sync::OnceLock;

fn compare(tick: u64, names: Vec<&'static str>, mut vector: Option<&mut Vec<u8>>) {
    let mismatch = ScratchMismatch { tick: Tick(tick), types: names };
    let expected = mismatch.to_string();
    let count = mismatch.types.len() as u64;
    let mut part = [0; 128];
    let mut text = Vec::new();
    if let Some(v) = &mut vector {
        v.extend_from_slice(&tick.to_le_bytes());
        v.extend_from_slice(&count.to_le_bytes());
    }
    let mut consume = |index: u64, scalar: u32, next: u64, action: u32| {
        let r = k::gc_scratch_text(tick, count, index, scalar, &mut part).unwrap();
        assert_eq!((r.index, r.action), (next, action), "input {mismatch:?}");
        let chunk = &part[..r.written as usize];
        std::str::from_utf8(chunk).unwrap();
        text.extend_from_slice(chunk);
        if let Some(v) = &mut vector {
            v.extend_from_slice(&scalar.to_le_bytes());
            v.extend_from_slice(&next.to_le_bytes());
            v.extend_from_slice(&action.to_le_bytes());
        }
    };
    consume(0, u32::MAX - 1, 0, u32::from(count > 0));
    for (i, name) in mismatch.types.iter().enumerate() {
        let index = i as u64;
        for ch in name.chars() {
            consume(index, u32::from(ch), index, 2);
        }
        let more = index + 1 < count;
        consume(index, u32::MAX, index + u64::from(more), u32::from(more));
    }
    assert_eq!(String::from_utf8(text).unwrap(), expected, "input {mismatch:?}");
    if let Some(v) = vector {
        v.extend_from_slice(&(expected.len() as u32).to_le_bytes());
        v.extend_from_slice(expected.as_bytes());
    }
}

mod recursive;

fn main() {
    let original = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let refusals = recursive::observe();
    std::panic::set_hook(original);
    std::fs::write("busy.txt", &refusals).unwrap();
    assert_eq!(refusals.lines().count(), 3);
    for line in refusals.lines() {
        let (name, reason) = line.split_once('\t').unwrap();
        let mut bytes = vec![0; reason.len()];
        let n = k::gc_scratch_busy(name.as_bytes(), &mut bytes).unwrap();
        assert_eq!(n as usize, reason.len());
        assert_eq!(bytes, reason.as_bytes());
    }
    let mut tape = Vec::new();
    for (tick, names) in [
        (0, vec![]),
        (1, vec!["Leaking"]),
        (9, vec!["", "game::S<core::U>", ""]),
        (10, vec!["\0\t\n\r\"'\\", "\u{7f}\u{ad}\u{301}"]),
        (u64::MAX, vec!["aé所𝄞", "¢€😀", "\u{1}\u{7ff}\u{800}\u{d7ff}\u{e000}\u{ffff}\u{10000}\u{10ffff}"]),
    ] {
        compare(tick, names, Some(&mut tape));
    }
    std::fs::write("message.bin", tape).unwrap();
    static ALPHABET: OnceLock<String> = OnceLock::new();
    let all = ALPHABET.get_or_init(|| (0..=0x10ffff).filter_map(char::from_u32).collect());
    let mut total = 0;
    for (i, ch) in all.char_indices() {
        let name = &all[i..i+ch.len_utf8()];
        compare(u64::from(u32::from(ch)).wrapping_mul(0x9e3779b97f4a7c15), vec![name], None);
        total += 1;
    }
    println!("Matched {total} Unicode scalars");
}

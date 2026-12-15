use std::collections::BTreeMap;

fn key(id: u32) -> (u32, [u8; 64]) {
    let mut bytes = [0; 64];
    bytes[63] = (255 - id * 13) as u8;
    (id % 3, bytes)
}
fn main() {
    for round in 0..4 {
        let mut rows = BTreeMap::new();
        for i in 0..52 {
            let id = (i * 7 + round + i / 9) % 16;
            let erase = i % 5 == 0 || i >= 37;
            let value = if i % 4 == 0 { 0 } else { u64::MAX - i as u64 };
            let slot = rows.range(..key(id)).count();
            let old = if erase { rows.remove(&key(id)) } else { rows.insert(key(id), (id, value)) };
            print!("{id} {} {} {} {slot} {} {value}", u32::from(erase), old.map_or(0, |(_, x)| x),
                   u32::from(old.is_some()), rows.len());
            for (stored, word) in rows.values() { print!(" {stored} {word}"); }
            println!();
        }
        println!();
    }
}

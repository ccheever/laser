// The driver's prefix is the original Metal map alias and FxHasher.
use std::hash::Hash;
fn main() {
    for round in 0..12u32 {
        let mut table = Map::default();
        for i in 0..96u32 {
            let n = if i < 8 { i } else { (i * 7 + i / 8 + round) % 8 };
            let key = match n {
                0 => (0, 0),
                1 => (u32::MAX, u32::MAX),
                2 => (round, 0),
                3 => (u32::MAX, round),
                _ => (round, n * 8 + 3),
            };
            let op = if i < 8 { 0 } else { (i / 7 + n) % 3 };
            let old = match op {
                0 => table.insert(key, i + 1),
                1 => table.remove(&key),
                _ => table.get(&key).copied(),
            };
            let mut hasher = FxHasher::default();
            key.hash(&mut hasher);
            println!("{} {} {} {} {} {} {}", op, key.0, key.1, i + 1, old.unwrap_or(0), table.len(), hasher.finish() % 8);
        }
        println!();
    }
}

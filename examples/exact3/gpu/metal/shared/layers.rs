use std::collections::BTreeMap;
fn main() {
    for round in 0..6 {
        let mut layers = BTreeMap::new();
        for n in 0..64 {
            let key = match (n * 11 + n / 8 + round) % 16 {
                0 => u32::MAX,
                1 => 0,
                v => u32::MAX / 17 * v,
            };
            let erase = n >= 16 && (n + round) % 5 <= 1;
            let before = layers.keys().position(|&k| k == key).unwrap_or(16);
            let slot = if erase {
                layers.remove(&key);
                before
            } else {
                layers.insert(key, n);
                layers.keys().position(|&k| k == key).unwrap()
            };
            print!("{key} {} {before} {slot} {}", u32::from(erase), layers.len());
            for id in layers.keys() { print!(" {id}"); }
            println!();
        }
        println!();
    }
}

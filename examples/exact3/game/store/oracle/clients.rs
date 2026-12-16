//! Stock Rust answers for the consumer-facing K graph.
use exact_game_data::{Data, Reader};
use exact_game_store::{Entity, PreparedMap};

fn fold(hash: u64, word: u64) -> u64 {
    (hash ^ word).wrapping_mul(1_099_511_628_211)
}

fn one<T: Data>(bytes: &[u8]) -> Option<T> {
    let mut r = Reader::new(bytes);
    let item = T::decode(&mut r).ok()?;
    r.finish().ok()?;
    Some(item)
}

fn decode() -> u64 {
    let mut hash = 17;
    for sample in 0..64 {
        let mut bytes = [0u8; 9];
        for (j, byte) in bytes.iter_mut().enumerate() {
            *byte = (sample * 73 + j * 29) as u8;
        }
        if sample < 2 { bytes[0] = sample as u8; }
        for len in 0..=9 {
            let b = &bytes[..len];
            for value in [
                one::<()>(b).map(|_| (0, 0)),
                one::<u8>(b).map(|v| (v as u64, 0)),
                one::<bool>(b).map(|v| (v as u64, 0)),
                one::<u32>(b).map(|v| (v as u64, 0)),
                one::<u64>(b).map(|v| (v, 0)),
                one::<Entity>(b).map(|v| (v.index as u64, v.generation as u64)),
            ] {
                let (lo, hi) = value.unwrap_or_default();
                hash = fold(fold(fold(hash, value.is_some() as u64), lo), hi);
            }
        }
    }
    hash
}

fn banks() -> u64 {
    let mut map = PreparedMap::<u64, u64>::default();
    let mut hash = 41;
    let mut replayed = 0;
    for epoch in 1..=12 {
        for i in 0..17 {
            let k = (i * 37 + epoch * 13) % 47;
            if (epoch + i) % 4 == 0 {
                map.remove(epoch, &k);
            } else {
                map.insert(epoch, k, epoch * 100 + i + 1);
            }
        }
        for k in 0..47 {
            hash = fold(hash, map.get(&k).copied().unwrap_or(0));
            hash = fold(hash, map.planned(epoch, &k).copied().unwrap_or(0));
        }
        // An edit abandoned in one epoch forces the next to rebuild its spare.
        if epoch % 3 != 1 {
            map.commit(epoch);
            map.settle();
        }
        replayed += map.take_replayed();
        for n in [map.len() as u64, map.peak() as u64, replayed] {
            hash = fold(hash, n);
        }
    }
    hash
}

fn main() {
    println!("{} {}", banks(), decode());
}

// Observations from the shipping, unmodified Rust implementations.
use exact_game_data::Writer;
use exact_game_store::{Indexed, Key, PagedVec, Staging};

fn fold(a: &mut u64, b: u64) {
    *a = a.wrapping_mul(257).wrapping_add(b);
}

fn main() {
    let mut hash = 11;
    let mut index = Indexed::<u64, u32>::new();
    for i in 0..16 {
        index.prepare();
        let slot = index.prepare_insert(i * 4 + 1);
        index.publish_insert(slot, i as u32);
        index.publish();
    }
    let arrivals: Vec<u64> = (0..65).collect();
    index.prepare();
    index.locate_arrivals(arrivals.len(), arrivals.iter(), |key, slot, equal, before, next| {
        for word in [*key, slot as u64, equal as u64,
                     *before.map(|p| p.1).unwrap_or(&u32::MAX) as u64,
                     *next.map(|p| p.1).unwrap_or(&u32::MAX) as u64] {
            fold(&mut hash, word);
        }
    });
    let mut stage = Staging::<u64>::default();
    for i in 0..128 {
        let slot = stage.acquire();
        stage[slot] = i + 1;
    }
    for i in 0..128 {
        if i % 7 != 0 {
            stage.release(i);
        }
    }
    stage.compact(|v| *v != 0, |slot, row| {
        fold(&mut hash, slot as u64);
        fold(&mut hash, *row);
    });
    let mut a = PagedVec::<u32>::new();
    let mut b = PagedVec::<u32>::new();
    for i in 0..137 {
        a.push(i);
        if i < 132 {
            b.push(i + u32::from(i % 9 == 0));
        }
    }
    a.differing_rows(&b, |row| fold(&mut hash, row.into()));
    let mut wire = Writer::new();
    Key::write("abcd", &mut wire);
    fold(&mut hash, u64::from_le_bytes(wire.as_bytes().try_into().unwrap()));
    println!("{hash}");
}

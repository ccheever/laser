use exact_game_core::{data, Data, PagedMap};
use std::io::{self, Write};
include!("rolls.rs");

fn word(out: &mut Vec<u8>, n: u32) {
    out.extend(n.to_le_bytes());
}

fn run<V: Data + Copy + 'static>(
    n: u32,
    value: impl Fn(u32) -> V,
    number: impl Fn(V) -> u32,
) -> Vec<u8> {
    let mut out = vec![];
    let mut map = PagedMap::new();
    let mut roll = rolls(n as u64 * 7919 + 1);
    word(&mut out, n);
    for i in 0..n {
        let k = if n == 40 {
            (roll() % (4 * n as u64)) as u32 * 2
        } else {
            i
        };
        map.insert(k, value(i));
        word(&mut out, k);
    }
    let frozen = map.clone();
    let probes = [0, 2, 7, 9, 13, 16, 19, 29, 69, 70, u32::MAX];
    let mut scan = frozen.sorted_reader();
    word(&mut out, probes.len() as u32);
    for k in probes {
        word(&mut out, k);
        let got = scan(&k);
        word(&mut out, got.map_or(u32::MAX, |(_, i)| i));
        word(&mut out, got.map_or(0, |(v, _)| number(v)));
    }
    let hint = |k| frozen.sorted_reader()(&k).map_or(u32::MAX, |x| x.1);
    map.remove(&7);
    map.insert(2000, value(0));
    let edits = [
        (7, 17, hint(7)),
        (14, 42, hint(14)),
        (19, 11, hint(19)),
        (18, 44, hint(18)),
        (69, 91, hint(69)),
        (3000, 5, u32::MAX),
        (14, 96, 0),
    ];
    word(&mut out, edits.len() as u32);
    for (k, v, h) in edits {
        word(&mut out, k);
        word(&mut out, v);
        word(&mut out, h);
    }
    map.insert_hinted(edits.into_iter().map(|(k, v, h)| (k, value(v), h)));
    let mut changed = vec![];
    map.changes(&frozen, |k| changed.push(k));
    word(&mut out, changed.len() as u32);
    for key in changed {
        word(&mut out, key);
    }
    for m in [&map, &frozen] {
        let bytes = data::encode(m);
        out.extend(m.digest(true).to_le_bytes());
        word(&mut out, bytes.len() as u32);
        out.extend(bytes);
    }
    out
}
fn main() {
    let mut stream = io::stdout().lock();
    for n in [1, 20, 40, 70] {
        for bytes in [run(n, |x| x, |x| x), run(n, |_| (), |_| 0)] {
            stream
                .write_all(&(bytes.len() as u32).to_le_bytes())
                .unwrap();
            stream.write_all(&bytes).unwrap();
        }
    }
}

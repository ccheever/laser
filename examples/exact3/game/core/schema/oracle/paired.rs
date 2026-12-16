// The retained projection returns a path or no path. Compare it with
// the original Shape implementation on equal, differing and invalid pairs.
use exact_game_core::{
    data::{self, Shape},
    *,
};
include!("adapter/labels.rs");
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("SCHEMA_ABI"));
}

#[derive(Clone, Copy, Data)]
enum State {
    Empty,
    Active { items: [Option<u32>; 2] },
    Label(data::Str<8>),
}

fn main() {
    let shape = Vec::<State>::shape();
    let mut names = data::Writer::new();
    labels(&shape, "", &mut names);
    let mut wire = data::Writer::new();
    shape.encode(&mut wire);
    let mut words = vec![0; 12 + 8 * wire.as_bytes().len()];
    let mut labels = vec![0; names.as_bytes().len()];
    let mut seed = 0x65fe81ba_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut counts = [0u32; 3];
    for i in 0..1_000_000 {
        let n = next() as usize % 6;
        let mut rows = Vec::new();
        for _ in 0..n {
            rows.push(match next() % 3 {
                0 => State::Empty,
                1 => State::Active {
                    items: [
                        Some(next() as u32),
                        (next() & 1 == 0).then(|| next() as u32),
                    ],
                },
                _ => State::Label(
                    data::Str::new(["", "\n", "💡", "abcdefgh", "\0\r"][next() as usize % 5])
                        .unwrap(),
                ),
            });
        }
        let mut a = data::encode(&rows);
        let mut b = a.clone();
        let k = next() as usize % b.len();
        match i % 10 {
            0 => {
                b.truncate(k);
            }
            1 => {
                a.truncate(k);
            }
            2 => {
                b[k] = next() as u8;
            }
            3 if n != 0 => {
                b[4] = (i / 10) as u8;
            }
            4 => {
                rows.push(State::Empty);
                b = data::encode(&rows);
            }
            5 => {
                a[0..4].copy_from_slice(&u32::MAX.to_le_bytes());
            }
            6..=8 if n != 0 => {
                let j = next() as usize % n;
                rows[j] = match rows[j] {
                    State::Active { mut items } => {
                        items[1] = Some(next() as u32);
                        State::Active { items }
                    }
                    State::Label(_) => State::Label(data::Str::new("altered").unwrap()),
                    _ => State::Active {
                        items: [None, None],
                    },
                };
                b = data::encode(&rows);
            }
            _ => {}
        }
        let mut keys = Vec::new();
        let expected = match shape.first_difference(
            &mut data::Reader::new(&a),
            &mut data::Reader::new(&b),
            &mut keys,
        ) {
            Ok(Some(_)) => {
                counts[0] += 1;
                Some(shape.path_names(&keys))
            }
            Ok(None) => {
                counts[1] += 1;
                None
            }
            Err(_) => {
                counts[2] += 1;
                None
            }
        };
        let mut dst = [0; 128];
        let size = gc::gc_schema_retained(
            wire.as_bytes(),
            names.as_bytes(),
            &[&a[..], &b[..]].concat(),
            a.len() as u32,
            &mut words,
            &mut labels,
            &mut dst,
        )
        .unwrap();
        let got = (size != u32::MAX).then(|| std::str::from_utf8(&dst[..size as usize]).unwrap());
        assert_eq!(got, expected.as_deref(), "case {i} {a:?} {b:?}");
    }
    println!("{counts:?}");
}

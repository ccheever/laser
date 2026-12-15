// Feed the reexported types directly. Deliberately unequal keys can be
// given identical full hashes. No hashbrown iteration order is promised.
use exact_layout::no_std_collections::{HashMap, HashSet};
use std::io::{BufWriter, Write};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Key(u32, u32);
impl core::hash::Hash for Key {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        state.write_u32(self.1);
    }
}

fn batch(file: &mut impl Write, mask: u32, operations: &[(u32, u32, u32)]) {
    let mut map = HashMap::new();
    let mut set = HashSet::new();
    let mut output = Vec::new();
    for &(op, bits, input) in operations {
        let hash = bits.wrapping_mul(2654435761) & mask;
        let key = Key(bits, hash);
        let value = match op {
            1 => map.insert(key, input),
            2 => map.get(&key).copied(),
            3 => Some(map.contains_key(&key) as u32),
            4 => map.remove(&key),
            5 => Some(*map.entry(key).or_insert_with(|| input)),
            6 => {
                let old = map.entry(key).or_default();
                *old = old.wrapping_add(input);
                Some(*old)
            }
            7 => Some(map.is_empty() as u32),
            8 => {
                let mut entries = map.iter();
                let digest = entries.by_ref().fold(0u32, |h, (k, v)| {
                    h.wrapping_add(k.0.wrapping_mul(65599) ^ v)
                });
                assert!(entries.next().is_none());
                Some(digest)
            }
            9 => Some(set.insert(key) as u32),
            10 => {
                let answer = map.get_mut(&key);
                answer.map(|v| {
                    *v ^= input;
                    *v
                })
            }
            11 => {
                map.reserve(input as usize);
                Some(map.len() as u32)
            }
            12 => Some(*map.entry(key).or_insert(input)),
            13 => {
                map.extend([(key, input)]);
                map.get(&key).copied()
            }
            14 => Some(map.len() as u32),
            15 => {
                let mut entries = map.clone().into_iter();
                let mut digest = 0u32;
                let mut left = map.len();
                while let Some((k, v)) = entries.next() {
                    left -= 1;
                    assert_eq!(entries.size_hint(), (left, Some(left)));
                    digest = digest.wrapping_add(k.0.wrapping_mul(65599) ^ v);
                }
                assert_eq!(left, 0);
                assert!(entries.next().is_none() && entries.next().is_none());
                Some(digest)
            }
            16 | 17 => {
                let mut other = map.clone();
                if op == 16 {
                    other.insert(key, input);
                }
                Some((map == other) as u32)
            }
            _ => unreachable!(),
        };
        output.extend([
            op,
            bits,
            hash,
            input,
            value.is_some() as u32,
            value.unwrap_or(0),
            map.len() as u32,
            set.len() as u32,
        ]);
    }
    file.write_all(&(operations.len() as u32).to_le_bytes())
        .unwrap();
    for value in output {
        file.write_all(&value.to_le_bytes()).unwrap();
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let mut file = BufWriter::new(std::fs::File::create(path).unwrap());
    if let Some(input) = std::env::args().nth(2) {
        let bytes = std::fs::read(input).unwrap();
        let mut rest = bytes.as_slice();
        while !rest.is_empty() {
            let count = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            rest = &rest[4..];
            let mut cases = Vec::with_capacity(count);
            for (i, pair) in rest[..count * 8].chunks_exact(8).enumerate() {
                let op = u32::from_le_bytes(pair[..4].try_into().unwrap());
                let key = u32::from_le_bytes(pair[4..].try_into().unwrap());
                cases.push((op, key, i as u32 + 1));
            }
            batch(&mut file, u32::MAX, &cases);
            rest = &rest[count * 8..];
        }
    }
    for mask in [u32::MAX, 0, 3, 255] {
        let mut ops = vec![(7, 0, 0), (2, 0, 0), (3, u32::MAX, 0), (4, 1, 0), (8, 0, 0)];
        for key in [0, 1, 2, 3, 255, 256, 1 << 31, u32::MAX] {
            for op in [1, 2, 3, 5, 6, 9, 9, 10, 1, 8, 7] {
                ops.push((op, key, u32::MAX));
            }
        }
        for key in [1 << 31, 0, 2, 255, u32::MAX, 3, 1, 256] {
            for op in [4, 2, 4, 8, 7] {
                ops.push((op, key, 0));
            }
        }
        batch(&mut file, mask, &ops);
    }
    batch(
        &mut file,
        1,
        &[
            (11, 0, 0),
            (11, 0, 4),
            (12, 4, 0),
            (12, 4, 1),
            (13, 4, 3),
            (13, 8, 7),
            (11, 0, 2),
            (11, 0, 3),
            (2, 8, 0),
            (11, 0, 62),
            (4, 4, 0),
            (8, 0, 0),
        ],
    );
    // Include a hole, a reused token, unequal lengths, unequal values,
    // a matching replacement and an initially and finally empty map.
    for mask in [0, u32::MAX] {
        let mut cases = Vec::new();
        for edit in [
            (7, 0, 0),
            (1, 0, 77),
            (1, u32::MAX, 1),
            (1, 3, 5),
            (4, u32::MAX, 0),
            (1, 7, 3),
            (4, 3, 0),
            (4, 0, 0),
            (4, 7, 0),
        ] {
            cases.push(edit);
            cases.push((15, 0, 0));
            cases.push((17, 0, 0));
            for (key, value) in [(0, 77), (7, 0), (3, 5), (u32::MAX, 2)] {
                cases.push((16, key, value));
            }
        }
        batch(&mut file, mask, &cases);
    }
    let mut seed = 0x5d1ef2u32;
    for _ in 0..64 {
        let mut ops = Vec::new();
        for _ in 0..256 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            ops.push((1 + (seed >> 16) % 10, (seed >> 8) % 63, seed));
        }
        batch(&mut file, [u32::MAX, 15, 7, 3][(seed >> 30) as usize], &ops)
    }
}

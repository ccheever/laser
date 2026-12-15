// Fixed-width calls into the unmodified crate. Program state for a resumed write
// is private, so those rows carry the exact pre- and post-state from observation.
use super::*;
use exact_layout::no_std_collections::DefaultHasher;
use std::hash::Hasher;
use std::path::Path;

fn key(c: &mut Cases, kind: u32, index: u32, generation: u32, scene: u32) {
    let node = NodeKey { index, generation };
    let slot = match kind {
        1 => index.slot(),
        2 => FragmentId(index).slot(),
        3 => node.slot(),
        4 => (node, scene).slot(),
        _ => unreachable!(),
    };
    let mut v = [0; 64];
    v[..5].copy_from_slice(&[22, kind, index, generation, scene]);
    c.check(
        v,
        &[
            slot as u32,
            (slot >> 32) as u32,
            (slot >> 64) as u32,
            (slot >> 96) as u32,
        ],
    );
}
fn write(c: &mut Cases, before: u64, bytes: &[u8], after: u64) {
    let mut v = [0; 64];
    assert!(bytes.len() <= 240);
    v[..4].copy_from_slice(&[23, before as u32, (before >> 32) as u32, bytes.len() as u32]);
    for (i, &byte) in bytes.iter().enumerate() {
        v[4 + i / 4] |= u32::from(byte) << ((i % 4) * 8);
    }
    let seed = DefaultHasher::new().finish();
    let default = DefaultHasher::default().finish();
    c.check(
        v,
        &[
            after as u32,
            (after >> 32) as u32,
            seed as u32,
            (seed >> 32) as u32,
            default as u32,
            (default >> 32) as u32,
        ],
    );
}
fn word(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().unwrap())
}
fn wide(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[..8].try_into().unwrap())
}
pub fn generate(c: &mut Cases, root: &Path) {
    let data = std::fs::read(root.join("keys.in")).unwrap();
    assert_eq!(data.len() % 20, 0);
    for v in data.chunks_exact(20) {
        key(c, word(v), word(&v[4..]), word(&v[8..]), word(&v[12..]));
    }
    let writes = std::fs::read(root.join("writes.in")).unwrap();
    let mut data = writes.as_slice();
    while !data.is_empty() {
        let n = word(&data[16..]) as usize;
        write(c, wide(data), &data[20..20 + n], wide(&data[8..]));
        data = &data[20 + n..];
    }
    let mut rng = Random(0xc010_5e55_f011_aa11);
    for index in [
        0,
        1,
        63,
        64,
        255,
        256,
        65535,
        65536,
        0x7fffffff,
        0x80000000,
        u32::MAX,
    ] {
        for kind in 1..=4 {
            key(c, kind, index, u32::MAX, u32::MAX);
            key(c, kind, index, 0, 0);
        }
    }
    for i in 0..1024 {
        key(
            c,
            1 + i % 4,
            rng.coordinate(),
            rng.coordinate(),
            rng.coordinate(),
        );
    }
    for i in 0..=240 {
        let data: Vec<u8> = (0..i).map(|_| rng.next() as u8).collect();
        let mut h = DefaultHasher::new();
        let pivot = i / 3;
        for part in [&data[..pivot], &data[pivot..], &[]] {
            let before = h.finish();
            h.write(part);
            write(c, before, part, h.finish());
        }
    }
}

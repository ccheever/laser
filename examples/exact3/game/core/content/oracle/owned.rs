// Canonical words and vector bytes from the stock game data provider.
use exact_game_core::data::{decode, encode, Hasher};
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("CONTENT_ABI"));
}
fn hash(bytes: &[u8]) -> u64 {
    let mut h = Hasher::new();
    h.bytes(bytes);
    h.finish()
}
fn main() {
    let mut seed = 0xc98d_f142_6a70_51b3_u64;
    let (mut pair_ok, mut blob_ok, mut total) = (0, 0, 0);
    for i in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let setup = match i % 128 {
            0 => 0,
            1 => u32::MAX,
            _ => seed as u32,
        };
        let current = match i % 128 {
            0 => u32::MAX,
            1 => 0,
            _ => (seed >> 32) as u32,
        };
        let mut a = encode(&setup);
        let mut b = encode(&current);
        match i % 8 {
            0 => a.truncate(i / 8 % 4),
            1 => b.truncate(i / 8 % 4),
            2 => a.push(seed as u8),
            3 => b.push(seed as u8),
            _ => {}
        }
        let expected = decode::<u32>(&a).ok().zip(decode::<u32>(&b).ok());
        let mut dst = [0x55; 8];
        let ok = k::gc_content_argument_words(&a, &b, &mut dst).unwrap();
        assert_eq!(ok, expected.is_some(), "pair {i} {a:?} {b:?}");
        if let Some((before, after)) = expected {
            assert_eq!(
                dst.as_slice(),
                [encode(&before), encode(&after)].concat(),
                "pair {i} {seed:016x}"
            );
            pair_ok += 1;
        } else {
            assert_eq!(dst, [0x55; 8], "rejected pair {i} wrote output");
        }
        let count = (seed % 65) as usize;
        let fill = seed.rotate_right(16) as u8;
        let data = vec![fill; count];
        let canonical = encode(&data);
        let digest = hash(&canonical);
        let kind = seed.rotate_right(37);
        assert_eq!(
            k::gc_content_owned_digest(kind, &canonical).unwrap(),
            digest,
            "digest {i} {seed:016x}"
        );
        let mut out = [0x55; 69];
        let n = if i % 7 == 0 {
            canonical.len() - 1
        } else {
            canonical.len()
        };
        let result =
            k::gc_content_blob_history(kind, count as u32, current, fill, &mut out[..n]).unwrap();
        if n < canonical.len() {
            assert_eq!(result.code, 8, "capacity {i} {seed:016x}");
            assert_eq!(out, [0x55; 69], "capacity {i} wrote output");
        } else {
            assert_eq!(
                (result.code, result.digest, result.count),
                (0, digest, n as u32),
                "blob {i} {seed:016x}"
            );
            assert_eq!(&out[..n], canonical, "blob {i} {seed:016x}");
            blob_ok += 1;
        }
        total += 1;
    }
    println!("argument_words {total} {pair_ok}");
    println!("blob_history {total} {blob_ok}");
    println!("owned_digest {total} {total}");
}

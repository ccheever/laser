use super::{k, r};
use r::{fnv1a, Hasher};
fn new() -> k::GDSip {
    k::gd_keyed(0x61672e7463617865, 0x31687361682e656d).unwrap()
}

#[test]
fn every_partition_and_prefix_keeps_state() {
    let bytes: Vec<_> = (0..257).map(|i| (i * 183 + 17) as u8).collect();
    for n in 0..=bytes.len() {
        let mut reference = Hasher::new();
        reference.raw(&bytes[..n]);
        let before = reference.finish();
        reference.u64(!before);
        assert_eq!(
            k::gd_fnv(0xcbf29ce484222325, &bytes[..n]).unwrap(),
            fnv1a(&bytes[..n])
        );
        for split in 0..=n {
            let first = k::gd_hash_raw(&new(), &bytes[..split], 1).unwrap();
            let second = k::gd_hash_raw(&first, &bytes[split..n], 1).unwrap();
            assert_eq!(k::gd_finish(&second, 1, 3).unwrap(), before);
            let next = k::gd_word(&second, !before, 1).unwrap();
            assert_eq!(k::gd_finish(&next, 1, 3).unwrap(), reference.finish());
            assert_eq!(k::gd_finish(&second, 1, 3).unwrap(), before);
            assert_eq!(first.count, split as u64);
        }
    }
}

#[test]
fn invalid_tail_and_overflow_at_both_entry_points() {
    for held in 0..8 {
        let mut clean = k::gd_hash_raw(&new(), &b"abcdefg"[..held], 1).unwrap();
        let mut forged = clean;
        forged.tail |= u64::MAX << (held * 8);
        assert_eq!(k::gd_finish(&clean, 1, 3), k::gd_finish(&forged, 1, 3));
        assert_eq!(k::gd_word(&clean, 33, 1), k::gd_word(&forged, 33, 1));
        assert_eq!(
            k::gd_hash_raw(&clean, b"new bytes", 1),
            k::gd_hash_raw(&forged, b"new bytes", 1)
        );
        let mut expected = k::gd_word(&clean, 33, 1).unwrap();
        clean.count = u64::MAX - 7 + held as u64;
        expected.count = clean.count;
        assert_eq!(k::gd_word(&clean, 33, 1).unwrap(), expected);
        assert_eq!(k::gd_hash_raw(&clean, &[0; 8], 1).unwrap(), clean);
    }
}

#[test]
fn variant_id_matches_static_schema_and_wide_rounds() {
    for i in 0..8192u64 {
        let id = i.wrapping_mul(0xbf58476d1ce4e5b9);
        let tag = (id >> 20) as u32;
        let a = k::gd_word(&new(), id, 1).unwrap();
        let b = k::gd_word(&a, tag as u64, 1).unwrap();
        assert_eq!(k::gd_finish(&b, 1, 3).unwrap(), r::variant_id(id, tag));
    }
    // Zero-round compression on a complete word with high round count only
    // on the empty write exercises the widened signature without a huge run.
    assert_eq!(k::gd_hash_raw(&new(), &[], u64::MAX).unwrap(), new());
}

#[test]
#[allow(deprecated)]
fn other_keys() {
    use std::hash::{Hasher as _, SipHasher};
    let mut x = 0x2545_f491_4f6c_dd1d_u64;
    let bytes: Vec<_> = (0..600)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x >> 32) as u8
        })
        .collect();
    for len in 0..300 {
        let lo = 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(len as u64);
        let hi = !(len as u64) << 17;
        let mut theirs = SipHasher::new_with_keys(lo, hi);
        let msg = &bytes[len..2 * len];
        theirs.write(msg);
        let a = k::gd_keyed(lo, hi).unwrap();
        let v = k::gd_hash_raw(&a, msg, 2).unwrap();
        assert_eq!(k::gd_finish(&v, 2, 4).unwrap(), theirs.finish());
        assert_eq!(
            k::gd_variant_id(lo, hi as u32).unwrap(),
            r::variant_id(lo, hi as u32)
        );
    }
    for before in 0..=8 {
        let a = k::gd_hash_raw(&new(), &bytes[..before], 1).unwrap();
        let b = k::gd_word(&a, 0x0102030405060708, 1).unwrap();
        let c = k::gd_hash_bytes(&b, &bytes[before..40], 1).unwrap();
        let d = k::gd_hash_str(&c, b"a name", 1).unwrap();
        let mut raw = bytes[..before].to_vec();
        raw.extend([8, 7, 6, 5, 4, 3, 2, 1]);
        raw.extend((40 - before as u64).to_le_bytes());
        raw.extend(&bytes[before..40]);
        raw.extend(6u64.to_le_bytes());
        raw.extend(b"a name");
        assert_eq!(d, k::gd_hash_raw(&new(), &raw, 1).unwrap());
        let mut h = Hasher::new();
        h.raw(&raw);
        assert_eq!(k::gd_finish(&d, 1, 3).unwrap(), h.finish());
    }
    assert_eq!(
        k::gd_variant_fingerprint(b"kind", b"Full").unwrap(),
        r::variant_fingerprint("kind", "Full")
    );
}

//! Link the original data crate unmodified as the independent reference.
use game_k::{codec::ffi as f, digest::ffi as k};
use oracle::{fnv1a, Hasher, Writer};

fn new() -> k::GameSip {
    k::game_keyed(0x61672e7463617865, 0x31687361682e656d).unwrap()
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
            k::game_fnv(0xcbf29ce484222325, &bytes[..n]).unwrap(),
            fnv1a(&bytes[..n])
        );
        for split in 0..=n {
            let first = k::game_raw(&new(), &bytes[..split], 1).unwrap();
            let second = k::game_raw(&first, &bytes[split..n], 1).unwrap();
            assert_eq!(k::game_finish(&second, 1, 3).unwrap(), before);
            let next = k::game_word(&second, !before, 1).unwrap();
            assert_eq!(k::game_finish(&next, 1, 3).unwrap(), reference.finish());
            assert_eq!(k::game_finish(&second, 1, 3).unwrap(), before);
            assert_eq!(first.count, split as u64);
        }
    }
}

#[test]
fn refusal_preserves_destination_and_cursor() {
    for n in 0..=10 {
        let mut dst = [0xa5; 12];
        let value = 0x8070605040302010u64;
        let ok = f::game_put(&mut dst[1..1 + n], value).unwrap();
        assert_eq!(ok, n <= 8);
        let mut expected = [0xa5; 12];
        if ok {
            expected[1..1 + n].copy_from_slice(&value.to_le_bytes()[..n]);
            let mut raw = [0; 8];
            raw[..n].copy_from_slice(&expected[1..1 + n]);
            assert_eq!(
                f::game_get(&dst[1..1 + n]).unwrap(),
                u64::from_le_bytes(raw)
            );
        }
        assert_eq!(dst, expected);
    }
    for at in [0, 1, 8, u64::MAX - 1, u64::MAX] {
        for limit in [0, 1, 8, u64::MAX] {
            for n in [0, 1, 2, 8, u64::MAX] {
                let want = at.checked_add(n).filter(|&end| end <= limit);
                let got = f::game_take(at, n, limit).unwrap();
                assert_eq!(
                    (got.ok, got.end),
                    (want.is_some() as u32, want.unwrap_or(at))
                );
            }
        }
    }
    for byte in 0..=255 {
        assert_eq!(f::game_boolean(byte).unwrap(), (byte as u32).min(2));
    }
    for n in [0, 1, 2, 255, u32::MAX] {
        for left in [0, 1, 2, 255, u32::MAX as u64, u64::MAX] {
            assert_eq!(f::game_length(n, left).unwrap(), (n as u64) <= left);
        }
    }
}

#[test]
fn canonical_floats_keep_zero_and_collapse_nan() {
    let mut w = Writer::new();
    let mut r = 0x85676696d7fb7e2du64;
    let edges = [
        0,
        1,
        1 << 63,
        1 << 31,
        0x7fc00001,
        0xff800001,
        0x7ff0000000000000,
        0x7ff0000000000001,
        u64::MAX,
    ];
    for i in 0..100_000 {
        r ^= r << 13;
        r ^= r >> 7;
        r ^= r << 17;
        let bits = edges.get(i).copied().unwrap_or(r);
        w.clear();
        w.f32(f32::from_bits(bits as u32));
        w.f64(f64::from_bits(bits));
        assert_eq!(
            &w.as_bytes()[..4],
            &f::game_canonical32(bits as u32).unwrap().to_le_bytes()
        );
        assert_eq!(
            &w.as_bytes()[4..],
            &f::game_canonical64(bits).unwrap().to_le_bytes()
        );
    }
}

#[test]
fn invalid_tail_and_overflow_at_both_entry_points() {
    for held in 0..8 {
        let mut clean = k::game_raw(&new(), &b"abcdefg"[..held], 1).unwrap();
        let mut forged = clean;
        forged.tail |= u64::MAX << (held * 8);
        assert_eq!(k::game_finish(&clean, 1, 3), k::game_finish(&forged, 1, 3));
        assert_eq!(k::game_word(&clean, 33, 1), k::game_word(&forged, 33, 1));
        assert_eq!(
            k::game_raw(&clean, b"new bytes", 1),
            k::game_raw(&forged, b"new bytes", 1)
        );
        let mut expected = k::game_word(&clean, 33, 1).unwrap();
        clean.count = u64::MAX - 7 + held as u64;
        expected.count = clean.count;
        assert_eq!(k::game_word(&clean, 33, 1).unwrap(), expected);
        assert_eq!(k::game_raw(&clean, &[0; 8], 1).unwrap(), clean);
    }
}

#[test]
fn variant_id_matches_static_schema_and_wide_rounds() {
    for i in 0..8192u64 {
        let id = i.wrapping_mul(0xbf58476d1ce4e5b9);
        let tag = (id >> 20) as u32;
        let a = k::game_word(&new(), id, 1).unwrap();
        let b = k::game_word(&a, tag as u64, 1).unwrap();
        assert_eq!(
            k::game_finish(&b, 1, 3).unwrap(),
            oracle::variant_id(id, tag)
        );
    }
    // Zero-round compression on a complete word with high round count only
    // on the empty write exercises the widened signature without a huge run.
    assert_eq!(k::game_raw(&new(), &[], u64::MAX).unwrap(), new());
}

#[test]
#[cfg(target_pointer_width = "64")]
#[ignore = "over four billion rounds per compression"]
fn wide_rounds_with_real_word() {
    const N: usize = (1usize << 32) + 1;
    let mut oracle = oracle::Sip::<N, 3>::keyed(0x61672e7463617865, 0x31687361682e656d);
    let word = std::hint::black_box(0x7061636b65646b21u64);
    oracle.u64(word);
    let s = k::game_raw(&new(), &word.to_le_bytes(), N as u64).unwrap();
    assert_eq!(k::game_finish(&s, N as u64, 3).unwrap(), oracle.finish());
}

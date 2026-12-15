#[allow(dead_code)]
#[path = "abi/crypto.rs"]
mod k;
use exact_data_crypto as reference;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0
    }
    fn usize(&mut self, bound: usize) -> usize {
        ((self.next() >> 32) as usize) % bound
    }
    fn fill(&mut self, buf: &mut [u8]) {
        let mut i = 0;
        while i < buf.len() {
            let w = self.next().to_le_bytes();
            let take = (buf.len() - i).min(8);
            buf[i..i + take].copy_from_slice(&w[..take]);
            i += take;
        }
    }
}

// Reference ChaCha20 block (RFC 8439 §2.3) matching rust/data/crypto/src/lib.rs,
// used only for checking counter wrap past u32::MAX where AgentStream::keyed is private.
fn chacha_block(key: [u8; 32], nonce: [u8; 12], counter: u32) -> [u8; 64] {
    let word = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let mut state = [0u32; 16];
    state[..4].copy_from_slice(&[0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574]);
    for i in 0..8 {
        state[4 + i] = word(&key[i * 4..]);
    }
    state[12] = counter;
    for i in 0..3 {
        state[13 + i] = word(&nonce[i * 4..]);
    }
    let mut x = state;
    let quarter = |x: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize| {
        x[a] = x[a].wrapping_add(x[b]);
        x[d] = (x[d] ^ x[a]).rotate_left(16);
        x[c] = x[c].wrapping_add(x[d]);
        x[b] = (x[b] ^ x[c]).rotate_left(12);
        x[a] = x[a].wrapping_add(x[b]);
        x[d] = (x[d] ^ x[a]).rotate_left(8);
        x[c] = x[c].wrapping_add(x[d]);
        x[b] = (x[b] ^ x[c]).rotate_left(7);
    };
    for _ in 0..10 {
        quarter(&mut x, 0, 4, 8, 12);
        quarter(&mut x, 1, 5, 9, 13);
        quarter(&mut x, 2, 6, 10, 14);
        quarter(&mut x, 3, 7, 11, 15);
        quarter(&mut x, 0, 5, 10, 15);
        quarter(&mut x, 1, 6, 11, 12);
        quarter(&mut x, 2, 7, 8, 13);
        quarter(&mut x, 3, 4, 9, 14);
    }
    let mut out = [0u8; 64];
    for (i, w) in x.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&w.wrapping_add(state[i]).to_le_bytes());
    }
    out
}

fn check_digest_one(bits: u32, alg: reference::Sha, data: &[u8], check_parted: bool, tag: &str) {
    let expected = reference::digest(alg, data);
    let mut got = [55u8; 65];
    assert_eq!(
        k::crypto_digest(bits, data, &mut got[..expected.len()]).unwrap() as usize,
        expected.len(),
        "{tag}: exact-size digest failed (sha={bits}, len={})",
        data.len()
    );
    assert_eq!(
        &got[..expected.len()],
        expected.as_slice(),
        "{tag}: digest mismatch (sha={bits}, len={})",
        data.len()
    );
    assert_eq!(got[expected.len()], 55, "{tag}: overwrote past digest");
    if check_parted {
        let mut short = [77u8; 64];
        assert_eq!(
            k::crypto_digest(bits, data, &mut short[..expected.len() - 1]).unwrap(),
            0,
            "{tag}: short dst accepted"
        );
        assert_eq!(short, [77u8; 64], "{tag}: short dst modified");
        let cut = data.len() & !127;
        let mut st = [0u64; 8];
        if cut > 0 {
            assert!(
                k::crypto_digest_part(bits, &mut st, &data[..cut], 0).unwrap(),
                "{tag}: part failed (sha={bits}, cut={cut})"
            );
        }
        let mut parted = [66u8; 64];
        assert_eq!(
            k::crypto_digest_last(bits, &mut st, &data[cut..], cut as u64, &mut parted[..expected.len()])
                .unwrap() as usize,
            expected.len(),
            "{tag}: last failed (sha={bits}, len={}, cut={cut})",
            data.len()
        );
        assert_eq!(
            &parted[..expected.len()],
            expected.as_slice(),
            "{tag}: parted digest mismatch (sha={bits}, len={}, cut={cut})",
            data.len()
        );
    }
}

fn check_digests() {
    let algs = [
        (256u32, reference::Sha::Sha256),
        (384u32, reference::Sha::Sha384),
        (512u32, reference::Sha::Sha512),
    ];
    let mut rng = Rng(0x2026_1215_d16e_5701);
    let mut count = 0u64;
    let mut buf = vec![0u8; 65_540];

    // Unknown algorithm tags must refuse and leave destination untouched.
    for bad in [0u32, 1, 128, 224, 255, 257, 383, 385, 511, 513, u32::MAX] {
        let mut dst = [88u8; 64];
        assert_eq!(k::crypto_digest(bad, b"abc", &mut dst).unwrap(), 0);
        assert_eq!(dst, [88u8; 64]);
    }

    // Every length 0..=520 with 4 fill patterns, one-shot and parted.
    for pattern in 0..4u8 {
        for len in 0..=520usize {
            match pattern {
                0 => buf[..len].fill(0),
                1 => buf[..len].fill(0xff),
                2 => {
                    for (i, b) in buf[..len].iter_mut().enumerate() {
                        *b = (i % 251) as u8;
                    }
                }
                _ => rng.fill(&mut buf[..len]),
            }
            for &(bits, alg) in &algs {
                check_digest_one(bits, alg, &buf[..len], true, "exhaustive-0..520");
                count += 1;
            }
        }
    }

    // Every SHA-256 (64B) and SHA-512 (128B) block and padding boundary up to 65,537.
    let boundaries = [
        55usize, 56, 57, 63, 64, 65, 111, 112, 113, 119, 120, 121, 127, 128, 129, 191, 192, 193,
        255, 256, 257, 511, 512, 513, 1023, 1024, 1025, 4095, 4096, 4097, 65535, 65536, 65537,
    ];
    for &len in &boundaries {
        rng.fill(&mut buf[..len]);
        for &(bits, alg) in &algs {
            check_digest_one(bits, alg, &buf[..len], true, "boundary");
            count += 1;
        }
    }

    // 1,000,000 generated digest comparisons across all 3 algorithms.
    let mut small = [0u8; 512];
    for i in 0..1_000_000u64 {
        let (bits, alg) = algs[(i % 3) as usize];
        let len = match i % 10 {
            0..=5 => rng.usize(301),
            6..=8 => boundaries[rng.usize(18)], // up to 257
            _ => rng.usize(513),
        };
        rng.fill(&mut small[..len]);
        check_digest_one(bits, alg, &small[..len], (i & 31) == 0, "generated-digest");
        count += 1;
    }
    println!(
        "{count} digest comparisons passed (lengths 0..=520, block boundaries, parted, 1M generated)"
    );
}

fn check_streams() {
    let mut rng = Rng(0x2026_1215_57ea_0002);
    let mut count = 0u64;

    // Invalid UTF-8 labels must be refused without touching state.
    let bad_utf8: &[&[u8]] = &[
        &[0xff],
        &[0x80],
        &[0xc0, 0xaf],
        &[0xe0, 0x80, 0xaf],
        &[0xed, 0xa0, 0x80],
        &[0xf0, 0x90, 0x80],
        b"valid-prefix\xff",
    ];
    for bad in bad_utf8 {
        let mut state = [42u32; 33];
        assert!(!k::crypto_new(1, bad, &mut state).unwrap());
        assert_eq!(state, [42u32; 33]);
    }

    // Labels around the 12-byte cut (including multi-byte UTF-8 split at byte 12) and edge seeds.
    let labels = [
        "",
        "a",
        "typescript",
        "rust",
        "12345678901",
        "123456789012",
        "1234567890123",
        "12345678901日本語",
        "日本語のラベル",
        "ééééééé",
        "😀😀😀😀",
    ];
    for seed in [0u64, 1, 0x0123_4567_89ab_cdef, u64::MAX - 1, u64::MAX] {
        for label in labels {
            let mut rust = reference::AgentStream::new(seed, label);
            let mut state = [0u32; 33];
            assert!(k::crypto_new(seed, label.as_bytes(), &mut state).unwrap());
            let mut total = 0usize;
            for n in [0usize, 1, 62, 1, 64, 65, 127, 129, 256] {
                let mut a = vec![0u8; n];
                let mut b = vec![0u8; n];
                rust.fill(&mut a);
                assert!(k::crypto_fill(&mut state, &mut b).unwrap());
                assert_eq!(a, b, "stream edge mismatch seed={seed} label={label:?} n={n}");
                total += n;
                assert_eq!(state[12] as usize, (total + 63) / 64);
                assert_eq!(state[32] as usize, if total == 0 { 64 } else { (total - 1) % 64 + 1 });
                count += 1;
            }
        }
    }

    // Counters past one byte (> 255) and past two bytes (> 65535), compared against Rust.
    {
        let mut rust = reference::AgentStream::new(0xdead_beef_cafe_babe, "counter-past-byte");
        let mut state = [0u32; 33];
        assert!(k::crypto_new(0xdead_beef_cafe_babe, b"counter-past-byte", &mut state).unwrap());
        let mut a = vec![0u8; 65_536];
        let mut b = vec![0u8; 65_536];
        // 65 chunks * 65,536 = 4,259,840 bytes = 66,560 blocks (past 255 and past 65,535).
        for chunk in 0..65usize {
            rust.fill(&mut a);
            assert!(k::crypto_fill(&mut state, &mut b).unwrap());
            assert_eq!(a, b, "high counter chunk {chunk} mismatch");
            count += 1;
        }
        assert_eq!(state[12], 66_560);
        // Also draw an unaligned tail across block boundary 66,560 -> 66,562.
        let mut ta = [0u8; 131];
        let mut tb = [0u8; 131];
        rust.fill(&mut ta);
        assert!(k::crypto_fill(&mut state, &mut tb).unwrap());
        assert_eq!(ta, tb);
        assert_eq!(state[12], 66_563);
        count += 1;
    }

    // Counter wrap at u32::MAX -> 0 -> 1 via crypto_keyed.
    {
        let key = [0x5au8; 32];
        let nonce = *b"wrap-counter";
        let mut state = [0u32; 33];
        assert!(k::crypto_keyed(&key, &nonce, u32::MAX - 1, &mut state).unwrap());
        let mut got = [0u8; 256];
        assert!(k::crypto_fill(&mut state, &mut got).unwrap());
        let mut want = [0u8; 256];
        for (i, ctr) in [u32::MAX - 1, u32::MAX, 0, 1].into_iter().enumerate() {
            want[i * 64..(i + 1) * 64].copy_from_slice(&chacha_block(key, nonce, ctr));
        }
        assert_eq!(got, want, "counter wrap u32::MAX -> 0 mismatch");
        assert_eq!(state[12], 2);
        count += 1;
    }

    // 1,000,000 generated stream operations (new, fill, clone) compared with Rust.
    let mut a = [0u8; 256];
    let mut b = [0u8; 256];
    let mut rust = reference::AgentStream::new(1, "init");
    let mut state = [0u32; 33];
    assert!(k::crypto_new(1, b"init", &mut state).unwrap());
    for i in 0..1_000_000u64 {
        if i % 16 == 0 {
            let seed = rng.next();
            let label = labels[rng.usize(labels.len())];
            rust = reference::AgentStream::new(seed, label);
            assert!(k::crypto_new(seed, label.as_bytes(), &mut state).unwrap());
        }
        let n = match i % 8 {
            0 => 0,
            1 => 1,
            2 => 63,
            3 => 64,
            4 => 65,
            5 => 127,
            6 => 128,
            _ => rng.usize(257),
        };
        rust.fill(&mut a[..n]);
        assert!(k::crypto_fill(&mut state, &mut b[..n]).unwrap());
        assert_eq!(&a[..n], &b[..n], "generated stream mismatch at op {i}, n={n}");
        if i % 256 == 7 {
            let mut copy = rust.clone();
            let mut clone = state;
            let mut ca = [0u8; 70];
            let mut cb = [0u8; 70];
            copy.fill(&mut ca);
            assert!(k::crypto_fill(&mut clone, &mut cb).unwrap());
            assert_eq!(ca, cb, "generated clone mismatch at op {i}");
        }
        count += 1;
    }
    println!(
        "{count} stream comparisons passed (12B UTF-8 cuts, counters past 256/65536/u32::MAX, 1M generated)"
    );
}

fn check_uuids() {
    let mut rng = Rng(0x2026_1215_001d_0003);
    let mut count = 0u64;

    // Every byte value 0..=255 at every position, including version (6) and variant (8).
    for pos in 0..16usize {
        for val in 0..=255u8 {
            let mut bytes = [0u8; 16];
            bytes[pos] = val;
            let mut dst = [42u8; 37];
            assert_eq!(k::crypto_format_uuid(&bytes, &mut dst[..36]).unwrap(), 36);
            assert_eq!(&dst[..36], reference::format_uuid(bytes).as_bytes());
            assert_eq!(dst[36], 42);
            count += 1;
        }
    }

    // Every short destination length 0..=35 must refuse and leave buffer untouched.
    for short_len in 0..36usize {
        let mut dst = [99u8; 36];
        assert_eq!(k::crypto_format_uuid(&[0xab; 16], &mut dst[..short_len]).unwrap(), 0);
        assert_eq!(dst, [99u8; 36]);
    }

    // 1,000,000 generated UUIDs compared against Rust.
    for i in 0..1_000_000u64 {
        let mut bytes = [0u8; 16];
        rng.fill(&mut bytes);
        let mut dst = [42u8; 37];
        if (i & 1023) == 0 {
            assert_eq!(k::crypto_format_uuid(&bytes, &mut dst[..35]).unwrap(), 0);
            assert_eq!(dst, [42u8; 37]);
        }
        assert_eq!(k::crypto_format_uuid(&bytes, &mut dst[..36]).unwrap(), 36);
        assert_eq!(
            &dst[..36],
            reference::format_uuid(bytes).as_bytes(),
            "generated UUID mismatch at {i}"
        );
        assert_eq!(dst[36], 42);
        count += 1;
    }
    println!("{count} UUID comparisons and short-buffer retries passed");
}

fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        let mut state = [0; 33];
        let mut rust = reference::AgentStream::new(1, "typescript");
        assert!(k::crypto_new(1, b"typescript", &mut state).unwrap());
        let mut buf = [0; 4096];
        let start = std::time::Instant::now();
        let mut checksum = 0u64;
        for i in 0..4096 {
            if mode == "k" {
                assert!(k::crypto_fill(&mut state, &mut buf).unwrap());
            } else {
                rust.fill(&mut buf);
            }
            checksum += std::hint::black_box(&buf)[i] as u64;
        }
        println!("{} {}", start.elapsed().as_nanos(), checksum);
        return;
    }

    check_digests();
    check_streams();
    check_uuids();

    // The 4 GiB finding, reproduced at the raw binding boundary: a K slice
    // length is 32 bits, so the binding refuses 2^32 bytes in one call. The
    // adapter gives longer input in parts (oracle/adapter/lib.rs), which the
    // integrate stage compares with Rust.
    let long = vec![0u8; 1 << 32];
    let mut dst = [0u8; 64];
    assert!(matches!(
        k::crypto_digest(256, &long, &mut dst),
        Err(k::LaserError::OverflowTrap)
    ));
    println!("a slice of 2^32 bytes is refused by the binding in one call");
}

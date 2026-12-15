#[path = "trustabi/trust.rs"]
mod k;
use exact_trust::*;

struct SplitMix(u64);
impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn usize(&mut self, bound: usize) -> usize {
        (self.next() as usize) % bound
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

fn origins() {
    let mut count = 0u64;
    let mut check = |s: &str| {
        for allow in [true, false] {
            assert_eq!(
                k::trust_valid_origin_url(s.as_bytes(), allow).unwrap(),
                valid_origin_url(s, allow),
                "{s:?} allow={allow}"
            );
            count += 1;
        }
    };
    for name in [
        "",
        "[::1]",
        "[::]",
        "[::ffff:1.2.3.4]",
        "[::ffff:01.2.3.4]",
        "[1234:2:3:4:5:6:7:8]",
        "[1:2:3:4:5:6:7:8::]",
        "[1::2::3]",
        "127.0.0.1",
        "evil@a",
        "-.foo",
        "a..",
        "foo.",
        "a-",
        "a.b-c",
        "a\u{85}",
        &"x".repeat(63),
        &"x".repeat(64),
    ] {
        for suffix in [
            "",
            ":0",
            ":65535/",
            ":65536",
            ":+3",
            ":00001",
            ":",
            "/%",
            "/%2f",
            "/é",
            "/a:b",
            "/?",
            "/a#z",
            "/\\",
            "/$&'()*+,;=:@",
        ] {
            for scheme in ["http", "https", "ftp"] {
                check(&format!("{scheme}://{name}{suffix}"));
            }
        }
    }

    // 1,000,000 generated origin URLs across schemes, DNS/IPv4/IPv6 hosts,
    // ports, paths, percent escapes, control chars and UTF-8.
    let schemes = ["https://", "http://", "HTTPS://", "ftp://", "https:", "", "http:///"];
    let hosts = [
        "example.com",
        "a.b-c.example.",
        "127.0.0.1",
        "[::1]",
        "[::]",
        "[2001:db8::1]",
        "[::ffff:192.0.2.1]",
        "[::ffff:0192.0.2.1]",
        "[1::2::3]",
        "[1:2:3:4:5:6:7:8]",
        "[1:2:3:4:5:6:7:8:9]",
        "bad-.example",
        "-bad.example",
        "a..b",
        "user@example.com",
        "",
    ];
    let ports = ["", ":0", ":1", ":80", ":443", ":00080", ":65535", ":65536", ":+80", ":", ":abc"];
    let paths = [
        "",
        "/",
        "/a/b-c_d.e~1",
        "/%2f%AF%00",
        "/%2",
        "/%2g",
        "/%",
        "/a?b",
        "/a#b",
        "/a\\b",
        "/a b",
        "/a\tb",
        "/é",
        "/$&'()*+,;=:@",
    ];
    let alpha = b"0129abefFZ[]:.-/%?@#\\ \t\n\r_~";
    let mut rng = SplitMix(0x2026_1215_0816_0001);
    let mut s = String::with_capacity(320);
    for i in 0..500_000u64 {
        s.clear();
        match i % 5 {
            0..=2 => {
                s.push_str(schemes[rng.usize(schemes.len())]);
                if i % 15 == 0 {
                    let labels = 1 + rng.usize(5);
                    for l in 0..labels {
                        if l > 0 {
                            s.push('.');
                        }
                        let len = 1 + rng.usize(65);
                        for _ in 0..len {
                            s.push(b"abc012-"[rng.usize(7)] as char);
                        }
                    }
                } else {
                    s.push_str(hosts[rng.usize(hosts.len())]);
                }
                s.push_str(ports[rng.usize(ports.len())]);
                s.push_str(paths[rng.usize(paths.len())]);
            }
            3 => {
                s.push_str("https://[");
                let len = rng.usize(44);
                for _ in 0..len {
                    s.push(b"01239abcdefABCDEF:.g[]"[rng.usize(22)] as char);
                }
                s.push(']');
                s.push_str(ports[rng.usize(ports.len())]);
                s.push_str(paths[rng.usize(paths.len())]);
            }
            _ => {
                if rng.usize(2) == 0 {
                    s.push_str("https://");
                }
                let len = rng.usize(40);
                for _ in 0..len {
                    s.push(alpha[rng.usize(alpha.len())] as char);
                }
            }
        }
        check(&s);
    }
    println!("{count} origins passed");
}

fn main() {
    if let Some(arg) = std::env::args().nth(1) {
        bench(&arg);
        return;
    }
    origins();
    primitives();
    security_edges();
    ed25519_million();
    parse_cases();
    direct();
    long_inputs();
}

// Verify that K's parted functions match Rust at and past 2^32 bytes, while
// confirming the single-slice binding still traps cleanly at 2^32 bytes.
fn long_inputs() {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    const PART: usize = 1 << 30;
    let len = (1usize << 32) + 77;
    let mut long = vec![0u8; len];
    // Mark ends and chunk boundaries so wrong offsets cannot accidentally match.
    long[0] = 0x11;
    long[PART - 1] = 0x22;
    long[PART] = 0x33;
    long[len - 1] = 0x44;

    // Single-slice binding refuses 2^32 bytes with OverflowTrap.
    let mut dst = [0u8; 32];
    assert!(matches!(
        k::trust_sha256_bytes(&long[..1 << 32], &mut dst),
        Err(k::LaserError::OverflowTrap)
    ));
    assert!(matches!(
        k::trust_ed25519(&[1; 32], &long[..1 << 32], &[0; 64]),
        Err(k::LaserError::OverflowTrap)
    ));

    // Parted SHA-256 matches exact_trust::sha256_bytes on 2^32 + 77 bytes.
    let want_sha = sha256_bytes(&long);
    let mut st32 = [0u32; 8];
    let mut before = 0usize;
    while long.len() - before > PART {
        assert!(k::trust_sha256_part(&mut st32, &long[before..before + PART], before as u64).unwrap());
        before += PART;
    }
    assert_eq!(
        k::trust_sha256_last(&mut st32, &long[before..], before as u64, &mut dst).unwrap(),
        32
    );
    assert_eq!(dst, want_sha, "parted trust SHA-256 mismatch on 2^32+77 bytes");

    // Parted Ed25519 matches ring on 2^32 + 77 bytes (valid and 1-bit flipped).
    let pair = Ed25519KeyPair::from_seed_unchecked(&[0x3cu8; 32]).unwrap();
    let key: [u8; 32] = pair.public_key().as_ref().try_into().unwrap();
    let sig: [u8; 64] = pair.sign(&long).as_ref().try_into().unwrap();
    let verify_parted = |msg: &[u8]| -> bool {
        let mut st64 = [0u64; 8];
        let first = PART - 64;
        assert!(k::trust_ed25519_part(&key, &sig, &msg[..first], &mut st64, 0).unwrap());
        let mut pos = first;
        while msg.len() - pos > PART {
            assert!(k::trust_ed25519_part(&key, &sig, &msg[pos..pos + PART], &mut st64, pos as u64).unwrap());
            pos += PART;
        }
        k::trust_ed25519_last(&key, &sig, &msg[pos..], &mut st64, pos as u64).unwrap()
    };
    assert!(verify_parted(&long), "parted Ed25519 rejected valid 2^32+77B sig");
    assert!(RingEd25519Verifier.verify(&key, &long, &sig));
    long[len - 1] ^= 1;
    assert!(!verify_parted(&long), "parted Ed25519 accepted flipped 2^32+77B sig");
    assert!(!RingEd25519Verifier.verify(&key, &long, &sig));
    println!("parted SHA-256 and Ed25519 matched Rust on 2^32+77 bytes");
}

fn primitives() {
    use ring::signature::{Ed25519KeyPair, KeyPair};
    let verifier = RingEd25519Verifier;
    let mut seed = 0xd4201337u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as u8
    };
    let mut count = 0;
    let mut compare = |key: &[u8; 32], msg: &[u8], sig: &[u8; 64]| {
        assert_eq!(
            k::trust_ed25519(key, msg, sig).unwrap(),
            verifier.verify(key, msg, sig),
            "{key:x?} {sig:x?}"
        );
        count += 1;
    };
    for n in [
        0, 1, 31, 32, 47, 48, 55, 56, 63, 64, 65, 111, 112, 119, 120, 127, 128, 129, 255, 512,
        1024, 2048, 8192, 16384,
    ] {
        let msg: Vec<_> = (0..n).map(|_| next()).collect();
        let pair =
            Ed25519KeyPair::from_seed_unchecked(&std::array::from_fn::<_, 32, _>(|_| next()))
                .unwrap();
        let key: [u8; 32] = pair.public_key().as_ref().try_into().unwrap();
        let sig: [u8; 64] = pair.sign(&msg).as_ref().try_into().unwrap();
        let mut got = [0; 64];
        assert_eq!(k::trust_sha256_bytes(&msg, &mut got).unwrap(), 32);
        assert_eq!(got[..32], sha256_bytes(&msg));
        assert_eq!(k::trust_sha256_hex(&msg, &mut got).unwrap(), 64);
        assert_eq!(got, sha256_hex(&msg).as_bytes());
        assert_eq!(k::trust_key_id(&key, &mut got).unwrap(), 64);
        assert_eq!(got, key_id(&key).as_bytes());
        compare(&key, &msg, &sig);
        for pos in [0, 31, 32, 63] {
            let mut bad = sig;
            bad[pos] ^= 1;
            compare(&key, &msg, &bad);
        }
        let mut bad = key;
        bad[5] ^= 2;
        compare(&bad, &msg, &sig);
        let mut other = msg.clone();
        other.push(0);
        compare(&key, &other, &sig);
    }
    for y in [0, 1, 2, 18, 19, 255] {
        for sign in [0, 128] {
            let mut key = [0; 32];
            key[0] = y;
            key[31] = sign;
            let mut sig = [0; 64];
            sig[0] = 1;
            compare(&key, b"", &sig);
            key.fill(255);
            key[31] = 127 + sign;
            key[0] = y;
            compare(&key, b"", &sig);
        }
    }
    println!("{count} Ed25519 comparisons, 72 hash comparisons passed");
}

fn security_edges() {
    let mut counts = [0; 2];
    for (i, line) in std::fs::read_to_string("edges.txt")
        .unwrap()
        .lines()
        .enumerate()
    {
        let mut fields = line.split(' ');
        let name = fields.next().unwrap();
        let key = unhex(fields.next().unwrap());
        let sig = unhex(fields.next().unwrap());
        let msg = unhex(fields.next().unwrap());
        let ok = ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, &key)
            .verify(&msg, &sig)
            .is_ok();
        assert_eq!(
            k::trust_ed25519(&key, &msg, &sig).unwrap(),
            ok,
            "{name} vector {i}"
        );
        counts[ok as usize] += 1;
    }
    println!(
        "{} ring edge comparisons ({} accepted, {} rejected)",
        counts[0] + counts[1],
        counts[1],
        counts[0]
    );
}

// Add k * L (little-endian 256-bit) to a 32-byte scalar, returning None if it
// would overflow 256 bits.
fn add_kl(s: &[u8; 32], k_mult: u64) -> Option<[u8; 32]> {
    const ORDER: [u8; 32] = [
        0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde,
        0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x10,
    ];
    let mut out = [0u8; 32];
    let mut carry = 0u64;
    for i in 0..32 {
        let sum = s[i] as u64 + ORDER[i] as u64 * k_mult + carry;
        out[i] = sum as u8;
        carry = sum >> 8;
    }
    (carry == 0).then_some(out)
}

// Compare K's Ed25519 accept/refuse against ring on 1,000,000 generated inputs:
// valid signatures, 1-bit flips in every field (key, R, S, msg), non-canonical S,
// small-order / torsion points, non-canonical field encodings, wrong lengths,
// and random tuples.
fn ed25519_million() {
    use ring::signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519};
    use std::sync::atomic::{AtomicU64, Ordering};

    const TOTAL: u64 = 1_000_000;
    const L_BYTES: [u8; 32] = [
        0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde,
        0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x10,
    ];
    // All 14 encodings of the 8 order-8 torsion points (canonical, y >= p, x = 0 with sign bit).
    const TORSION: [[u8; 32]; 14] = [
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128],
        [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128],
        [0xec, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f],
        [0xec, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
        [0xed, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f],
        [0xed, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
        [0xee, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x7f],
        [0xee, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
        [0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67, 0x0f, 0x2a, 0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac, 0x03, 0x7a],
        [0xc7, 0x17, 0x6a, 0x70, 0x3d, 0x4d, 0xd8, 0x4f, 0xba, 0x3c, 0x0b, 0x76, 0x0d, 0x10, 0x67, 0x0f, 0x2a, 0x20, 0x53, 0xfa, 0x2c, 0x39, 0xcc, 0xc6, 0x4e, 0xc7, 0xfd, 0x77, 0x92, 0xac, 0x03, 0xfa],
        [0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98, 0xf0, 0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53, 0xfc, 0x05],
        [0x26, 0xe8, 0x95, 0x8f, 0xc2, 0xb2, 0x27, 0xb0, 0x45, 0xc3, 0xf4, 0x89, 0xf2, 0xef, 0x98, 0xf0, 0xd5, 0xdf, 0xac, 0x05, 0xd3, 0xc6, 0x33, 0x39, 0xb1, 0x38, 0x02, 0x88, 0x6d, 0x53, 0xfc, 0x85],
    ];

    // Pre-generate 512 valid (key, msg, sig) tuples covering message lengths 0..=300
    // and SHA-512 block boundaries.
    let mut seed_rng = SplitMix(0x2026_1215_ed25_5190);
    let pairs: Vec<Ed25519KeyPair> = (0..64)
        .map(|_| {
            let mut seed = [0u8; 32];
            seed_rng.fill(&mut seed);
            Ed25519KeyPair::from_seed_unchecked(&seed).unwrap()
        })
        .collect();
    let msg_lens = [
        0usize, 1, 2, 15, 31, 32, 47, 48, 55, 56, 63, 64, 65, 111, 112, 113, 127, 128, 129, 175,
        176, 191, 192, 193, 255, 256, 300,
    ];
    let valid_pool: Vec<([u8; 32], Vec<u8>, [u8; 64])> = (0..512)
        .map(|idx| {
            let kp = &pairs[idx % pairs.len()];
            let len = if idx < 301 {
                idx
            } else {
                msg_lens[idx % msg_lens.len()]
            };
            let mut msg = vec![0u8; len];
            seed_rng.fill(&mut msg);
            let key: [u8; 32] = kp.public_key().as_ref().try_into().unwrap();
            let sig: [u8; 64] = kp.sign(&msg).as_ref().try_into().unwrap();
            (key, msg, sig)
        })
        .collect();

    let accepted = AtomicU64::new(0);
    let rejected = AtomicU64::new(0);
    const THREADS: u64 = 4;
    let chunk = TOTAL / THREADS;

    std::thread::scope(|scope| {
        for t in 0..THREADS {
            let start = t * chunk;
            let end = if t + 1 == THREADS { TOTAL } else { start + chunk };
            let valid_pool = &valid_pool;
            let pairs = &pairs;
            let accepted = &accepted;
            let rejected = &rejected;
            scope.spawn(move || {
                let mut rng = SplitMix(0x2026_1215_ed25_5191u64.wrapping_add(t * 0x9e37_79b9));
                let mut acc = 0u64;
                let mut rej = 0u64;
                let mut key_buf = Vec::with_capacity(96);
                let mut sig_buf = Vec::with_capacity(140);
                let mut msg_buf = Vec::with_capacity(320);

                for i in start..end {
                    let kind: &str;
                    let (key, msg, sig): (&[u8], &[u8], &[u8]) = match i % 20 {
                        // 50,000 valid signatures (freshly signed and pooled)
                        0 => {
                            if (i / 20) % 4 == 0 {
                                kind = "valid-fresh";
                                let kp = &pairs[rng.usize(pairs.len())];
                                let len = rng.usize(301);
                                msg_buf.resize(len, 0);
                                rng.fill(&mut msg_buf);
                                key_buf.clear();
                                key_buf.extend_from_slice(kp.public_key().as_ref());
                                sig_buf.clear();
                                sig_buf.extend_from_slice(kp.sign(&msg_buf).as_ref());
                                (&key_buf, &msg_buf, &sig_buf)
                            } else {
                                kind = "valid-pool";
                                let (k, m, s) = &valid_pool[(i as usize / 20) % valid_pool.len()];
                                (k.as_slice(), m.as_slice(), s.as_slice())
                            }
                        }
                        // 100,000 single-bit flips in key, R, S, and msg (covering every bit 0..256)
                        1 | 2 => {
                            let (k, m, s) = &valid_pool[rng.usize(valid_pool.len())];
                            key_buf.clear();
                            key_buf.extend_from_slice(k);
                            sig_buf.clear();
                            sig_buf.extend_from_slice(s);
                            msg_buf.clear();
                            msg_buf.extend_from_slice(m);
                            let which = (i / 20) % 4;
                            let bit = ((i / 80) % 256) as usize;
                            match which {
                                0 => {
                                    kind = "flip-key";
                                    key_buf[bit >> 3] ^= 1 << (bit & 7);
                                }
                                1 => {
                                    kind = "flip-R";
                                    sig_buf[bit >> 3] ^= 1 << (bit & 7);
                                }
                                2 => {
                                    kind = "flip-S";
                                    sig_buf[32 + (bit >> 3)] ^= 1 << (bit & 7);
                                }
                                _ => {
                                    kind = "flip-msg";
                                    if msg_buf.is_empty() {
                                        msg_buf.push(1 << (bit & 7));
                                    } else {
                                        let pos = rng.usize(msg_buf.len());
                                        msg_buf[pos] ^= 1 << (bit & 7);
                                    }
                                }
                            }
                            (&key_buf, &msg_buf, &sig_buf)
                        }
                        // 250,000 non-canonical S (S + k*L, high bits set, L, L+1, 2^256-1, random >= L)
                        3..=7 => {
                            let (k, m, s) = &valid_pool[rng.usize(valid_pool.len())];
                            key_buf.clear();
                            key_buf.extend_from_slice(k);
                            sig_buf.clear();
                            sig_buf.extend_from_slice(s);
                            msg_buf.clear();
                            msg_buf.extend_from_slice(m);
                            let orig_s: [u8; 32] = s[32..64].try_into().unwrap();
                            match (i / 20) % 6 {
                                0 | 1 => {
                                    kind = "s-plus-kl";
                                    let mult = 1 + (rng.next() % 15);
                                    if let Some(malleated) = add_kl(&orig_s, mult) {
                                        sig_buf[32..64].copy_from_slice(&malleated);
                                    } else {
                                        sig_buf[63] |= 0x80;
                                    }
                                }
                                2 => {
                                    kind = "s-high-bit";
                                    let hb = [0x20u8, 0x40, 0x80, 0xe0][rng.usize(4)];
                                    sig_buf[63] |= hb;
                                }
                                3 => {
                                    kind = "s-order-edge";
                                    let edge = match rng.usize(4) {
                                        0 => L_BYTES,
                                        1 => {
                                            let mut b = L_BYTES;
                                            b[0] = b[0].wrapping_add(1);
                                            b
                                        }
                                        2 => [0xffu8; 32],
                                        _ => {
                                            let mut b = [0xffu8; 32];
                                            b[0] = 0xed;
                                            b[31] = 0x7f;
                                            b
                                        }
                                    };
                                    sig_buf[32..64].copy_from_slice(&edge);
                                }
                                _ => {
                                    kind = "s-random-high";
                                    rng.fill(&mut sig_buf[32..64]);
                                    sig_buf[63] |= 0x10 + ((rng.next() as u8) & 0xe0);
                                }
                            }
                            (&key_buf, &msg_buf, &sig_buf)
                        }
                        // 150,000 small-order / torsion encodings as A, as R, and all-zero key
                        8..=10 => {
                            let a_idx = rng.usize(TORSION.len());
                            let r_idx = rng.usize(TORSION.len());
                            key_buf.clear();
                            sig_buf.clear();
                            msg_buf.resize(rng.usize(16), 0);
                            rng.fill(&mut msg_buf);
                            match (i / 20) % 4 {
                                0 => {
                                    kind = "torsion-both";
                                    key_buf.extend_from_slice(&TORSION[a_idx]);
                                    sig_buf.extend_from_slice(&TORSION[r_idx]);
                                    sig_buf.extend_from_slice(&[0u8; 32]);
                                }
                                1 => {
                                    kind = "zero-key";
                                    key_buf.extend_from_slice(&[0u8; 32]);
                                    sig_buf.extend_from_slice(&TORSION[if rng.usize(2) == 0 { 0 } else { 2 }]);
                                    sig_buf.extend_from_slice(&[0u8; 32]);
                                }
                                2 => {
                                    kind = "torsion-key-real-sig";
                                    let (_, m, s) = &valid_pool[rng.usize(valid_pool.len())];
                                    key_buf.extend_from_slice(&TORSION[a_idx]);
                                    sig_buf.extend_from_slice(s);
                                    msg_buf.clear();
                                    msg_buf.extend_from_slice(m);
                                }
                                _ => {
                                    kind = "real-key-torsion-r";
                                    let (k, m, s) = &valid_pool[rng.usize(valid_pool.len())];
                                    key_buf.extend_from_slice(k);
                                    sig_buf.extend_from_slice(&TORSION[r_idx]);
                                    sig_buf.extend_from_slice(&s[32..64]);
                                    msg_buf.clear();
                                    msg_buf.extend_from_slice(m);
                                }
                            }
                            (&key_buf, &msg_buf, &sig_buf)
                        }
                        // 200,000 non-canonical point encodings (y >= p, x=0 with sign bit, sign flips)
                        11..=14 => {
                            let (k, m, s) = &valid_pool[rng.usize(valid_pool.len())];
                            key_buf.clear();
                            key_buf.extend_from_slice(k);
                            sig_buf.clear();
                            sig_buf.extend_from_slice(s);
                            msg_buf.clear();
                            msg_buf.extend_from_slice(m);
                            match (i / 20) % 4 {
                                0 => {
                                    kind = "noncanon-key-y-ge-p";
                                    key_buf.fill(0xff);
                                    key_buf[0] = 0xecu8.wrapping_add(rng.usize(20) as u8);
                                    key_buf[31] = if rng.usize(2) == 0 { 0x7f } else { 0xff };
                                }
                                1 => {
                                    kind = "noncanon-r-y-ge-p";
                                    sig_buf[..32].fill(0xff);
                                    sig_buf[0] = 0xecu8.wrapping_add(rng.usize(20) as u8);
                                    sig_buf[31] = if rng.usize(2) == 0 { 0x7f } else { 0xff };
                                }
                                2 => {
                                    kind = "noncanon-x0-sign";
                                    let p = TORSION[[1, 3, 5, 7, 9][rng.usize(5)]];
                                    if rng.usize(2) == 0 {
                                        key_buf.copy_from_slice(&p);
                                    } else {
                                        sig_buf[..32].copy_from_slice(&p);
                                    }
                                    if rng.usize(2) == 0 {
                                        sig_buf[32..64].fill(0);
                                    }
                                }
                                _ => {
                                    kind = "sign-bit-flip";
                                    if rng.usize(2) == 0 {
                                        sig_buf[31] ^= 0x80;
                                    } else {
                                        key_buf[31] ^= 0x80;
                                    }
                                }
                            }
                            (&key_buf, &msg_buf, &sig_buf)
                        }
                        // 150,000 wrong key and signature lengths
                        15..=17 => {
                            kind = "wrong-len";
                            let mode = rng.usize(3);
                            let klen = if mode == 1 {
                                32
                            } else {
                                let l = rng.usize(65);
                                if l == 32 { 31 } else { l }
                            };
                            let slen = if mode == 0 {
                                64
                            } else {
                                let l = rng.usize(129);
                                if l == 64 { 63 } else { l }
                            };
                            key_buf.resize(klen, 0);
                            sig_buf.resize(slen, 0);
                            msg_buf.resize(rng.usize(65), 0);
                            rng.fill(&mut key_buf);
                            rng.fill(&mut sig_buf);
                            rng.fill(&mut msg_buf);
                            (&key_buf, &msg_buf, &sig_buf)
                        }
                        // 100,000 completely random keys, signatures, messages
                        _ => {
                            kind = "random";
                            key_buf.resize(32, 0);
                            sig_buf.resize(64, 0);
                            msg_buf.resize(rng.usize(257), 0);
                            rng.fill(&mut key_buf);
                            rng.fill(&mut sig_buf);
                            rng.fill(&mut msg_buf);
                            // Keep half with S < L so full decompression & curve arithmetic run.
                            if (i & 1) == 0 {
                                sig_buf[63] &= 0x0f;
                            }
                            (&key_buf, &msg_buf, &sig_buf)
                        }
                    };

                    let rust_ok = UnparsedPublicKey::new(&ED25519, key).verify(msg, sig).is_ok();
                    let k_ok = k::trust_ed25519(key, msg, sig).unwrap();
                    assert_eq!(
                        k_ok, rust_ok,
                        "Ed25519 MISMATCH at i={i} kind={kind}: k={k_ok} ring={rust_ok} key={key:02x?} sig={sig:02x?} msg={msg:02x?}"
                    );
                    if rust_ok {
                        acc += 1;
                    } else {
                        rej += 1;
                    }
                }
                accepted.fetch_add(acc, Ordering::Relaxed);
                rejected.fetch_add(rej, Ordering::Relaxed);
            });
        }
    });

    let acc = accepted.load(Ordering::Relaxed);
    let rej = rejected.load(Ordering::Relaxed);
    assert_eq!(acc + rej, TOTAL);
    assert!(acc > 50_000, "too few accepted signatures: {acc}");
    println!("{TOTAL} generated Ed25519 comparisons passed ({acc} accepted, {rej} rejected)");
}

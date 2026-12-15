#[path = "trustabi/trust.rs"]
mod k;
use exact_trust::*;
fn origins() {
    let mut count = 0;
    let mut check = |s: &str| {
        for allow in [true, false] {
            assert_eq!(
                k::trust_valid_origin_url(s.as_bytes(), allow).unwrap(),
                valid_origin_url(s, allow),
                "{s}"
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
    let mut seed = 17u32;
    let alphabet = b"012abfF8[]:.-/%?@Z\n ";
    for i in 0..4000 {
        let mut s = String::from(if i % 2 == 0 { "https://[" } else { "https://" });
        for _ in 0..i % 32 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(alphabet[(seed >> 16) as usize % alphabet.len()] as char);
        }
        if i % 2 == 0 {
            s.push(']');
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
    parse_cases();
    direct();
    long_inputs();
}

// A K slice length is 32 bits, so the binding refuses an argument of 2^32
// bytes where Rust hashes or verifies it. The adapter does not part these
// calls (BLOCKERS.md), so this is the 4 GiB difference, reproduced.
fn long_inputs() {
    let long = vec![0u8; 1 << 32];
    let mut dst = [0u8; 32];
    assert!(matches!(
        k::trust_sha256_bytes(&long, &mut dst),
        Err(k::LaserError::OverflowTrap)
    ));
    assert!(matches!(
        k::trust_ed25519(&[1; 32], &long, &[0; 64]),
        Err(k::LaserError::OverflowTrap)
    ));
    println!("2 calls with 2^32 bytes refused by the binding where Rust answers");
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

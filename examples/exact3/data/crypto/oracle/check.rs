#[path = "abi/crypto.rs"]
mod k;
use exact_data_crypto as reference;
fn main() {
    let mut seed = 0x18478291346u64;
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
    for i in 0..128 {
        let label = ["", "typescript", "rust", "12345678901日本語"][i % 4];
        let mut state = [42; 33];
        assert!(!k::crypto_new(0, &[0xff], &mut state).unwrap());
        assert_eq!(state, [42; 33]);
        let mut rust = reference::AgentStream::new(seed, label);
        assert!(k::crypto_new(seed, label.as_bytes(), &mut state).unwrap());
        let mut total = 0;
        for n in [0, 1, 62, 1, 64, 65, 127, 129, (seed % 500) as usize, 65536] {
            let mut a = vec![0; n];
            let mut b = a.clone();
            rust.fill(&mut a);
            assert!(k::crypto_fill(&mut state, &mut b).unwrap());
            assert_eq!(a, b);
            total += n;
            assert_eq!(state[12] as usize, (total + 63) / 64);
            assert_eq!(state[32] as usize, (total + 63) % 64 + 1);
            if n != 65536 {
                for (bits, alg) in [
                    (256, reference::Sha::Sha256),
                    (384, reference::Sha::Sha384),
                    (512, reference::Sha::Sha512),
                ] {
                    let expected = reference::digest(alg, &a);
                    let mut got = [55; 65];
                    assert_eq!(
                        k::crypto_digest(bits, &a, &mut got[..expected.len() - 1]).unwrap(),
                        0
                    );
                    assert_eq!(got, [55; 65]);
                    assert_eq!(
                        k::crypto_digest(bits, &a, &mut got).unwrap() as usize,
                        expected.len()
                    );
                    assert_eq!(&got[..expected.len()], expected);
                    assert!(got[expected.len()..].iter().all(|&v| v == 55));
                }
            }
        }
        let mut clone = state;
        let mut copy = rust.clone();
        let mut a = [0; 128];
        let mut b = a;
        copy.fill(&mut a);
        assert!(k::crypto_fill(&mut clone, &mut b).unwrap());
        assert_eq!(a, b);
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    }
    println!("1280 draws, 128 clones and 3456 digest comparisons passed");
    for _ in 0..1000 {
        let bytes = std::array::from_fn(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 56) as u8
        });
        let mut dst = [42; 37];
        assert_eq!(k::crypto_format_uuid(&bytes, &mut dst[..35]).unwrap(), 0);
        assert_eq!(dst, [42; 37]);
        assert_eq!(k::crypto_format_uuid(&bytes, &mut dst).unwrap(), 36);
        assert_eq!(&dst[..36], reference::format_uuid(bytes).as_bytes());
        assert_eq!(dst[36], 42);
    }
    println!("1000 UUID comparisons and short-buffer retries passed");
    // The 4 GiB finding, reproduced: a K slice length is 32 bits, so the
    // binding refuses 2^32 bytes in one call. The adapter gives longer input
    // in parts (oracle/adapter/lib.rs), which the integrate stage compares
    // with Rust.
    let long = vec![0u8; 1 << 32];
    let mut dst = [0u8; 64];
    assert!(matches!(
        k::crypto_digest(256, &long, &mut dst),
        Err(k::LaserError::OverflowTrap)
    ));
    println!("a slice of 2^32 bytes is refused by the binding in one call");
}

use super::*;
include!("reference_chain.rs");
pub fn run() {
    let seed = 0x74727573746f7267u64;
    let mut state = seed;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut scan_state = seed;
    let mut draw = || {
        scan_state ^= scan_state << 13;
        scan_state ^= scan_state >> 7;
        scan_state ^= scan_state << 17;
        scan_state
    };
    let mut hits = [0; 11];
    let chain = Chain { root_digests: (0..17).map(|n| [n; 32]).collect() };
    let mut versions = seed;
    for i in 0..1_000_000 {
        versions = versions.wrapping_mul(6364136223846793005).wrapping_add(1);
        let v = match i % 5 {
            0 => versions,
            1 => (1u64 << 32) + 1 + versions % 17,
            2 => 0,
            _ => 1 + versions % 18,
        };
        let expected = chain.root_digest(v);
        assert_eq!(driver::root_digest(&chain.root_digests, i % 2 == 0, true, v), expected, "chain {i}");
        hits[10] += usize::from(expected.is_some());
        let mut digest = [0; 32];
        for b in digest.chunks_exact_mut(8) {
            b.copy_from_slice(&next().to_le_bytes());
        }
        let seq = match i % 30 {
            0 => 0,
            1 => u64::MAX,
            _ => next(),
        };
        let n = if i % 2 == 0 { seq } else { next() };
        let mut hash = digest;
        if next() % 2 == 0 {
            hash[next() as usize % 32] ^= 1
        }
        let prior = if next() % 7 == 0 {
            None
        } else {
            Some((seq, Some(digest)))
        };
        hits[0] += merge(false, prior, n, Some(hash), false) as usize;
        let prior = if next() % 4 == 0 {
            Some((seq, None))
        } else {
            prior
        };
        let h = (next() % 4 != 0).then_some(hash);
        hits[1] += merge(true, prior, n, h, false) as usize;
        hits[2] += clock(
            next(),
            next(),
            prior.map(|p| p.0),
            next(),
            next() % 2 == 0,
            false,
        ) as usize;
        marker((next() % 3) as u32, next(), false);
        hits[3] += 1;
        hits[6] += guards::signer(i as usize%28,1+(i/28%2) as u32,seq,false) as usize;
        hits[7] += guards::bound(i as usize%15,seq,false) as usize;
        hits[8] += finish::generated(i as usize,seq) as usize;
        hits[9] += finish::preserve(i as u32%16,seq,i%2==0,false) as usize;
        hits[5] += scan::random(&mut draw) as usize;
        hits[4] += stage::compare((next() % 8) as u8, (next() % 8) as u8, false) as usize;
    }
    for (kind, ok) in ["targets", "timestamp", "clock", "marker", "stage", "scan", "signer", "bound", "finish", "preserve", "chain"]
        .into_iter()
        .zip(hits)
    {
        assert!(ok > 0 && (kind == "marker" || kind == "preserve" || ok < 1_000_000));
        println!(
            "{}",
            json!({"kind":kind,"seed":seed,"ok":ok,"refused":1_000_000-ok})
        );
    }
}

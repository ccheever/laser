use std::hash::Hasher;
fn main() {
    let mut seed = Seed(137);
    for i in 0..4096 {
        let s = seed.bytes(i % 513);
        let split = seed.next() as usize % (s.len() + 1);
        let prior = seed.next();
        let crc = prior as u32;
        let mut ieee = crc32fast::Hasher::new_with_initial(crc);
        ieee.update(&s);
        for (cast, result) in [
            (false, ieee.finalize()),
            (true, crc32c::crc32c_append(crc, &s)),
        ] {
            let first = base_crc32(crc, &s[..split], cast).unwrap();
            assert_eq!(base_crc32(first, &s[split..], cast).unwrap(), result);
        }
        let mut h = fnv::FnvHasher::with_key(prior);
        h.write(&s);
        let first = base_fnv64(prior, &s[..split]).unwrap();
        assert_eq!(base_fnv64(first, &s[split..]).unwrap(), h.finish());
    }
    println!("4096 split streams each for FNV-1a, IEEE CRC-32 and CRC-32C");
}

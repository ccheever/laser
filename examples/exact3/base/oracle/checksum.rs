use std::hash::Hasher;
fn main() {
    let mut seed = Seed(137);
    for i in 0..4096 {
        let s = seed.bytes(i % 513);
        let split = seed.next() as usize % (s.len() + 1);
        let prior = seed.next();
        let mut h = fnv::FnvHasher::with_key(prior);
        h.write(&s);
        let first = base_fnv64(prior, &s[..split]).unwrap();
        assert_eq!(base_fnv64(first, &s[split..]).unwrap(), h.finish());
    }
    println!("4096 split FNV-1a byte streams");
}

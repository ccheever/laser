// Access to the private, structural entry codec, before seal verification.
pub fn dump_entry(v: &BakedMetalVariant) -> Vec<u8> {
    let mut w = Writer::default();
    v.put(&mut w);
    w.bytes
}
pub fn load_entry(bytes: &[u8]) -> BakedMetalVariant {
    let mut r = Reader(bytes);
    let v = BakedMetalVariant::get(&mut r).unwrap();
    assert!(r.0.is_empty());
    v
}

use std::fs;

pub fn run() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("row");
    let other = dir.path().join("expected");
    let mut count = 0;
    let mut compare = |p: &std::path::Path| {
        let expected = super::stock_cache::read_json::<Vec<u64>>(p);
        assert_eq!(super::adapted_cache::read_json::<Vec<u64>>(p), expected);
        count += 1;
    };
    compare(&path);
    compare(dir.path());
    let mut seed = 0x61782b19u64;
    for _ in 0..64 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let value = [seed, seed.rotate_left(19)];
        super::stock_cache::write_json(&other, &value).unwrap();
        super::adapted_cache::write_json(&path, &value).unwrap();
        let mut bytes = fs::read(&other).unwrap();
        assert_eq!(bytes, fs::read(&path).unwrap());
        compare(&path);
        let i = seed as usize % bytes.len();
        bytes[i] = 0xff;
        fs::write(&path, bytes).unwrap();
        compare(&path);
    }
    println!("cache={count}");
}

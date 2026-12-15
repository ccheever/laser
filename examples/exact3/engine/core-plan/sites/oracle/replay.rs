mod k {
    include!("abi/query.rs");
}
use std::{fs, path::Path};
fn number(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[..4].try_into().unwrap())
}
fn replay(path: &Path) -> usize {
    let s = fs::read(path).unwrap();
    let (words, code) = s[8..].split_at(s.len() - 8 - number(&s[4..]) as usize);
    let ints: Vec<u32> = words.chunks_exact(4).map(number).collect();
    let (p, mut requests) = ints.split_at(number(&s) as usize);
    let mut dst = vec![0; 2 * p.len() + 16];
    let mut n = 0;
    while !requests.is_empty() {
        let [op, id, a, b, size] = requests[..5].try_into().unwrap();
        let (want, rest) = requests[5..].split_at(size as usize);
        dst[..size as usize].fill(0xabababab);
        let status = k::cp_sites_query(p, code, op, id, a, b, &mut dst).unwrap();
        assert_eq!(status, 0, "{path:?} op {op} id {id}");
        assert_eq!(
            &dst[..want.len()],
            want,
            "{path:?} op {op} id {id} a {a} b {b}"
        );
        requests = rest;
        n += 1;
    }
    n
}
fn main() {
    let mut cases = 0;
    let mut n = 0;
    for path in fs::read_dir(std::env::args().nth(1).unwrap()).unwrap() {
        cases += 1;
        n += replay(&path.unwrap().path());
    }
    assert!(cases > 0);
    println!("{cases} plans {n} replies");
}

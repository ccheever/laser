use std::{hint::black_box, time::Instant};
fn run(k: bool) -> (u128,u64) {
    let start = Instant::now();
    let mut bytes = 0;
    for i in 0..100_000u32 {
        let name = black_box("viewport");
        let s = if k {
            let mut v = vec![0u8; name.len() + 11];
            let n = inline_ffi::cs_lifted(name.as_bytes(), i, &mut v).unwrap();
            v.truncate(n as usize);
            String::from_utf8(v).unwrap()
        } else {
            contract_syntax::inline::lifted(name, i)
        };
        bytes += black_box(s).len() as u64;
    }
    (start.elapsed().as_nanos(), bytes)
}
fn main() {
    for n in 0..8 {
        let (a,b) = (run(n%2==1),run(n%2==0));
        assert_eq!(a.1,b.1);
        let (rust,k) = if n%2==1 {(b,a)} else {(a,b)};
        println!("{n},{},{},{}",rust.0,k.0,k.1);
    }
}

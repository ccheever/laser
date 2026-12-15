use std::{hint::black_box, time::Instant};
#[path = "abi/params.rs"]
mod k;
fn batch(laser: bool) -> (u128, u64) {
    let now = Instant::now();
    let mut sum = 0u64;
    for _ in 0..20000 {
        let id = black_box("screens/post.contract#PostButton");
        let p = black_box("radius");
        let name = if laser {
            let mut v = vec![0; id.len() + p.len() + 17];
            let n = k::cl_params_token_name(id.as_bytes(), p.as_bytes(), &mut v).unwrap();
            v.truncate(n.try_into().unwrap());
            String::from_utf8(v).unwrap()
        } else {
            contract_lower::params::token_name(id, p)
        };
        sum += black_box(name).bytes().map(u64::from).sum::<u64>();
    }
    (now.elapsed().as_nanos(), sum)
}
fn main() {
    println!("20000 token names, Rust ns, K ns, checksum");
    for i in 0..9 {
        let mut a = batch(i % 2 == 1);
        let mut b = batch(i % 2 == 0);
        if i % 2 == 1 {
            std::mem::swap(&mut a, &mut b);
        }
        assert_eq!(a.1, b.1);
        println!("{i},{},{},{}", a.0, b.0, a.1);
    }
}

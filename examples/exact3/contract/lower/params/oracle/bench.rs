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
    println!("rows,Rust collision ns,K collision ns,K index ns,K entries ns,K chain ns");
    for n in [1000, 2000] {
        scale(n);
    }
    println!("params,markers,Rust shown ns,K shown ns,result bytes");
    for n in [2_000, 20_000, 100_000] {
        display(n);
    }
}

use contract_lower::params;
include!("token.rs");

fn pack(data: &mut Vec<u8>, key: &str, value: &str) {
    data.extend_from_slice(&u32::try_from(key.len()).unwrap().to_le_bytes());
    data.extend_from_slice(&u32::try_from(value.len()).unwrap().to_le_bytes());
    data.extend_from_slice(key.as_bytes());
    data.extend_from_slice(value.as_bytes());
}

fn scale(n: usize) {
    let mut components = vec![];
    let mut declarations = vec![];
    let mut defaults = vec![];
    let mut lines = vec![];
    let mut ps = vec![];
    for i in 0..n {
        let p = token(&format!("file{i}.contract#C{i}"), "x");
        pack(&mut components, &p.identity, "");
        pack(&mut declarations, &p.full, &p.token);
        pack(&mut lines, &p.full, "");
        pack(
            &mut defaults,
            &format!("param.x{i}"),
            &format!("param.x{}", i + 1),
        );
        ps.push(p);
    }
    for p in ps.iter().take(100) {
        pack(&mut lines, &p.full, "");
    }
    let mut rows = vec![0; 4 * (n + 100) + 2 * n];
    let mut dst = vec![0; 256 * n];
    let mut slots = vec![0; 5 * (8 * n + 1)];
    let mut marks = vec![0; 4 * n];
    let mut unused = vec![0; n];
    let start = Instant::now();
    let errors = params::collisions(black_box(&ps));
    let rust = start.elapsed().as_nanos();
    assert!(errors.is_empty());
    let start = Instant::now();
    assert_eq!(
        k::cl_params_collisions(&components, &mut rows, &mut dst).unwrap(),
        0
    );
    let collisions = start.elapsed().as_nanos();
    let start = Instant::now();
    assert_eq!(
        k::cl_params_resolver_new(&declarations, &mut slots).unwrap(),
        0
    );
    let index = start.elapsed().as_nanos();
    let start = Instant::now();
    assert_eq!(
        k::cl_params_entries(&declarations, &lines, &slots, &mut rows, &mut dst).unwrap(),
        0
    );
    let entries = start.elapsed().as_nanos();
    for (i, r) in rows[..4 * (n + 100)].chunks_exact(4).enumerate() {
        assert_eq!(r[0], if i < n { 0 } else { 4 });
        assert_eq!(r[1] as usize, i % n);
    }
    let start = Instant::now();
    assert_eq!(
        k::cl_params_unused(&defaults, b"param.x0", &mut marks, &mut unused).unwrap(),
        0
    );
    let chain = start.elapsed().as_nanos();
    assert!(marks[..n].iter().all(|&m| m == 2));
    println!("{n},{rust},{collisions},{index},{entries},{chain}");
}

// Include input packing and all output retries, as in the one-shot adapter.
fn display(n: usize) {
    let ps: Vec<_> = (0..n)
        .map(|i| token(&format!("file{i}.contract#Card{i}"), "x"))
        .collect();
    let words: Vec<_> = ps.iter().step_by(13).map(|p| p.token.as_str()).collect();
    let message = words.join(" ");
    let start = Instant::now();
    let expected = params::shown(black_box(&message), black_box(&ps));
    let rust = start.elapsed().as_nanos();
    let start = Instant::now();
    let mut names = Vec::new();
    for p in &ps {
        pack(&mut names, &p.token, &p.full);
    }
    let mut slots = vec![0; 5 * (2 * n + 1)];
    let mut lengths = vec![0; n];
    let mut dst = vec![0; message.len()];
    let got = loop {
        let count = k::cl_params_shown(
            message.as_bytes(),
            &names,
            &mut slots,
            &mut lengths,
            &mut dst,
        )
        .unwrap();
        if count != u32::MAX {
            dst.truncate(count as usize);
            break String::from_utf8(dst).unwrap();
        }
        dst.resize(2 * dst.len() + 1, 0);
    };
    let elapsed = start.elapsed().as_nanos();
    assert_eq!(got, expected);
    println!("{n},{},{rust},{elapsed},{}", words.len(), got.len());
}

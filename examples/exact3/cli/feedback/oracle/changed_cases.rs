mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
use bridge::library as k;
use serde_json::json;
use std::collections::BTreeSet;
include!("git_original.rs");
include!("git_adapted.rs");
fn check(s: &[u8], d: &[u8], show: bool) {
    let expected = rust_paths(s, d);
    let (n, slots, text) = count_paths(s, d);
    let actual = slots
        .chunks_exact(2)
        .filter(|p| p[1] != 0)
        .map(|p| {
            let a = p[0] as usize;
            let b = a + p[1] as usize;
            String::from_utf8(text[a..b].to_vec()).unwrap()
        })
        .collect::<BTreeSet<_>>();
    assert_eq!((n, &actual), (expected.len(), &expected), "{s:?} {d:?}");
    if show {
        println!("{}", json!([s, d, expected]))
    }
}
fn main() {
    let cases: &[(&[u8], &[u8])] = &[
        (b"", b""),
        (b" M a\0", b""),
        (b"xx_a\0M  abc\0bad", b""),
        (b"R  next\0 M old\0?? new\0", b""),
        (b" C next\0?? old\0", b""),
        (b"?? .exact3/x\0 M .exact3\0", b".exact3/\0.exact3/y\0"),
        (b" M a\0M  a\0", b"a\0b\0a"),
        (b" M \xff\0", b"\xef\xbf\xbd\0"),
        (b"R  .exact3/tmp\0?? prior\0 M y\0", b".exact3/\0.ab\0"),
        (b"C  copy\0old\0 R rename\0old\0", b"rename\0copy\0"),
        (b"?? \xf0\x90\0?? \xf0\x90\x80a\0", b"\xf0\x80\x80\x80\0"),
        (b" M x\nz\0M  /x/\0", b"\0\0\0\n\0"),
        (b"R  end", b"bare"),
        (b"R \0 M y\0", b"x\0y"),
        (b"\0", b".exact3"),
    ];
    if let Some(v) = std::env::args().nth(1) {
        let mut s = Vec::new();
        let mut d = Vec::new();
        for i in 0..500 {
            s.extend_from_slice(format!(" M dir/file-{i}\0").as_bytes());
            d.extend_from_slice(format!("dir/file-{}\0", i + 250).as_bytes());
        }
        let start = std::time::Instant::now();
        let mut n = 0;
        for _ in 0..100 {
            n += if v == "k" {
                std::hint::black_box(count_paths(&s, &d)).0
            } else {
                std::hint::black_box(rust_paths(&s, &d)).len()
            };
        }
        println!("{} {n}", start.elapsed().as_nanos());
        return;
    }
    for &(s, d) in cases {
        check(s, d, true)
    }
    let mut seed = 17u64;
    let mut byte = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 56) as u8
    };
    for _ in 0..10000 {
        let mut s = vec![];
        let mut d = vec![];
        for _ in 0..byte() % 24 {
            let name = (0..byte() % 24).map(|_| byte()).collect::<Vec<_>>();
            let tags: &[&[u8]] = &[b" R ", b"C  ", b"?? ", b" M ", b"R  ", b"xx", b""];
            s.extend_from_slice(tags[byte() as usize % tags.len()]);
            s.extend_from_slice(&name);
            if byte() % 8 != 0 {
                s.push(0)
            }
            if byte() % 2 == 0 {
                d.extend_from_slice(&name);
                d.push(0)
            }
        }
        check(&s, &d, false);
    }
}

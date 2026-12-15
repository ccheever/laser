include!("bounds.rs");
mod k {
    include!(env!("BINDINGS"));
}
use exact_diag as reference;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return bench();
    }
    let limit = usize::try_from(u32::MAX).unwrap();
    assert_eq!(wire_capacity(1, limit - 65537), Some(limit));
    assert_eq!(wire_capacity(1, limit - 65536), None);
    assert_eq!(wire_capacity(usize::MAX, 1), None);
    assert_eq!(larger_capacity(limit / 2), Some(limit - 1));
    assert_eq!(larger_capacity(limit / 2 + 1), None);
    assert_eq!(larger_capacity(usize::MAX), None);
    codec();
    let mut x = 4921u32;
    let mut bytes = vec![];
    for _ in 0..1000 {
        let mut dst = [0; 71];
        assert_eq!(k::dg_revision(&bytes, &mut dst).unwrap(), 71);
        assert_eq!(reference::revision(&bytes).as_bytes(), dst);
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        bytes.push((x >> 16) as u8);
    }
    println!("1000 revisions matched");
}
fn codec() {
    let mut t = vec![99; 16384];
    let mut b = vec![0; 65536];
    let mut dst = vec![0; 65536];
    let mut count = 0;
    let mut check = |s: &str| {
        let want = serde_json::from_str::<reference::Diagnostic>(s)
            .map(|d| serde_json::to_vec(&d).unwrap())
            .unwrap_or_default();
        let n = k::dg_codec(s.as_bytes(), &mut t, &mut b, &mut dst).unwrap();
        assert_ne!(n, u32::MAX);
        let n = usize::try_from(n).unwrap();
        assert_eq!(
            String::from_utf8_lossy(&dst[..n]),
            String::from_utf8_lossy(&want),
            "{s}"
        );
        count += 1;
    };
    for entry in reference::catalog::ENTRIES {
        let s = entry.record;
        check(s);
        check(&s.replacen('{', "{\"unknown\":null,", 1));
        check(&s.replacen('{', "{\"id\":\"x\",", 1));
        check(&s.replacen("\"message\":", "\"message\":123,\"m\":", 1));
        check(&s.replace("\"severity\": \"error\"", "\"severity\": \"other\""));
        check(&s.replace("\"id\": \"", r#""id": "\uD83D\uDE00\u0000\n\""#));
        check(&s[..s.rfind('}').unwrap()]);
    }
    println!("{count} diagnostic JSON outcomes matched");
}
fn bench() {
    let src = include_bytes!(concat!(env!("RUST_TREE"), "/diag/src/apply.rs"));
    let work = |k_first: bool| {
        let start = std::time::Instant::now();
        let mut last = String::new();
        for _ in 0..2000 {
            let input = std::hint::black_box(&src[..]);
            last = if k_first {
                let mut dst = vec![0; 71];
                assert_eq!(k::dg_revision(input, &mut dst).unwrap(), 71);
                String::from_utf8(dst).unwrap()
            } else {
                reference::revision(input)
            };
            std::hint::black_box(&last);
        }
        (last, start.elapsed().as_nanos())
    };
    println!("apply.rs 2000 revisions, Rust_ns K_ns digest");
    for i in 0..3 {
        let (r, k) = if i % 2 == 0 {
            (work(false), work(true))
        } else {
            let k = work(true);
            (work(false), k)
        };
        assert_eq!(r.0, k.0);
        println!("{} {} {}", r.1, k.1, r.0);
    }
}

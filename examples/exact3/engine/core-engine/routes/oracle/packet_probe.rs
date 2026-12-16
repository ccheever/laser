mod k {
    include!("abi/route.rs");
}
use k::*;

// A root and its dynamic child with a split open at the width boundary.
// The starting stack has one root visit. The second fixture deliberately
// gives the child the same name as its parent to exercise rtCheck.
fn packet(arg: &str, invalid: bool) -> (Vec<u64>, Vec<u8>) {
    let words = vec![
        600,
        0,
        1,
        arg.len() as u64,
        0,
        0,
        0,
        1,
        0,
        220,
        600,
        2,
        1,
        1,
        0,
        1,
        0,
        0,
        1,
        6,
        1,
        0,
        0,
        0,
        1,
        1,
        1,
        1,
        1,
        0,
        1,
        1,
        1,
        0,
        0,
    ];
    let child = if invalid { "x" } else { "d" };
    (words, format!("{arg}x/{child}/d/:idxxx/x").into_bytes())
}
fn call(op: u32, w: &[u64], s: &[u8], heap: usize) -> (u32, [u64; 64], [u8; 64]) {
    let mut out = [0; 64];
    let mut text = [0; 64];
    let status = ce_routes_apply(op, w, s, &mut vec![0; heap], &mut out, &mut text).unwrap();
    (status, out, text)
}
fn main() {
    let (mut w, s) = packet("/d/7", false);
    for n in 0..w.len() {
        assert_eq!(call(1, &w[..n], &s, 8192).0, 1, "words {n}");
    }
    for n in 0..s.len() {
        assert_eq!(call(1, &w, &s[..n], 8192).0, 1, "bytes {n}");
    }
    w.push(0);
    assert_eq!(call(1, &w, &s, 8192).0, 1);
    w.pop();
    let mut long = s.clone();
    long.push(0);
    assert_eq!(call(1, &w, &long, 8192).0, 1);
    let (code, p, _) = call(0, &w, &s, 8192);
    assert_eq!(code, 2);
    assert_eq!(&p[..6], &[1, 0, 1, 1, 1, 1]);
    w[15] = 0;
    assert_eq!(call(0, &w, &s, 8192).1[0], 0);
    w[15] = 1;
    for op in [0, 1, 3, 5] {
        let (code, p, d) = call(op, &w, &s, 8192);
        assert_eq!(code, 2);
        if op == 3 || op == 1 {
            assert_eq!(p[4], 2, "op {op} {p:?}");
            assert_eq!(p[16], 1);
            if op == 3 {
                assert_eq!(&d[..16], b"xxx/xidd/d/7xid7");
            } else {
                assert_eq!(&d[..14], b"xxx/xd/d/7xid7");
            }
            if op == 3 {
                assert_eq!(p[5], 1)
            } else {
                assert_eq!(p[5], 0)
            }
        }
        let mut done = false;
        for cap in 0..8193 {
            let got = call(op, &w, &s, cap);
            if got.0 == 2 {
                assert_eq!(got, (code, p, d), "cap {cap}");
                done = true;
                break;
            }
            assert_eq!(got.0, 0);
        }
        assert!(done);
    }
    let (w, s) = packet("/", true);
    let (status, p, _) = call(3, &w, &s, 8192);
    assert_eq!(status, 2);
    assert_eq!(p[0], 1);
}

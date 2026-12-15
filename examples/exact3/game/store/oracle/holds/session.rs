#![allow(dead_code)]
include!(env!("STORE_OWNER"));
use host::Session;

fn row(k: u32) -> u32 {
    if k < 4 { k % 2 } else { u32::MAX }
}

fn columns(k: u32) -> (&'static [u32], u32) {
    match k {
        4 | 7 => (&[0], 0),
        5 | 8 => (&[0, 1], 0),
        6 | 9 => (&[0, 1], 2),
        _ => (&[], 0),
    }
}

// Only two columns of the Rust fixture matter. Column 0 is everywhere,
// while column 1 is present on every third row.
fn acquire(s: &mut Session, kind: u32, prior: u32) -> u64 {
    let (cols, exclude) = columns(kind);
    let writes = matches!(kind, 2 | 3 | 7..=9 | 11);
    let mut reply = s.gs_acquire(0, row(kind), writes, true, cols, exclude, 0).unwrap();
    for _ in 0..4 {
        let request = reply >> 32;
        if request <= 1 { return reply; }
        assert!(request == 2 || request == 3);
        let (shape, probe) = if request == 2 { (kind, prior) } else { (prior, kind) };
        let (attrs, omitted) = columns(shape);
        let n = attrs.len() as u32;
        let mut ask = s.gs_next(0, n, omitted, 0, 0, 0).unwrap();
        for _ in 0..5 {
            if ask <= 1 { break; }
            let col = attrs[(ask >> 2) as usize];
            let answer = u32::from(col == 0 || row(probe) % 3 == 0);
            ask = s.gs_next(0, n, omitted, 0, ask, answer).unwrap();
        }
        assert!(ask <= 1);
        reply = s.gs_resume(0, reply as u32, 0, ask + 1).unwrap();
    }
    panic!("unresolved presence probe");
}

fn main() {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    for line in include_str!("vectors.csv").lines() {
        let a: Vec<u32> = line.split(',').map(|v| v.parse().unwrap()).collect();
        assert!(s.gs_empty(0).unwrap());
        assert_eq!(acquire(&mut s, a[1], 0), 0);
        assert!(!s.gs_empty(0).unwrap());
        let inner = acquire(&mut s, a[2], a[1]);
        if a[3] == 1 {
            assert_eq!(inner, 1);
            assert_eq!(s.gs_release(0, 1).unwrap(), 1);
        } else {
            assert_eq!(inner, 1 << 32);
        }
        assert_eq!(s.gs_release(0, 0).unwrap(), 0);
        assert_eq!(a[4], 1);
        assert_eq!(acquire(&mut s, a[2], 0), 0);
        assert_eq!(s.gs_release(0, 0).unwrap(), 0);
    }
    assert_eq!(acquire(&mut s, 2, 0), 0);
    assert_eq!(s.gs_writer(0, 0, u32::MAX).unwrap(), 0);
    assert_eq!(s.gs_release(0, 0).unwrap(), 0);
    assert_eq!(s.gs_writer(0, 0, u32::MAX).unwrap(), 5 << 32);
}

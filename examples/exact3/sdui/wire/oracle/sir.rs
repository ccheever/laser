use super::*;
fn rule(p: u16, flags: u8, order: u32, value: &[u8]) -> Vec<u8> {
    let mut b = vec![0, 0, 0, 0];
    b.extend(order.to_le_bytes());
    b.extend(p.to_le_bytes());
    b.push(flags);
    if flags & 8 != 0 {
        b.extend([1, 0, 1, 0]);
    }
    b.extend(value);
    let len = (b.len() - 2) as u16;
    b[..2].copy_from_slice(&len.to_le_bytes());
    b
}
fn blob(rules: &[Vec<u8>], subs: &[(u32, u32)]) -> Vec<u8> {
    let mut b = b"SIR1".to_vec();
    b.extend((rules.len() as u32).to_le_bytes());
    b.extend([0; 4]);
    for r in rules {
        b.extend(r)
    }
    for (a, i) in subs {
        b.extend(a.to_le_bytes());
        b.extend(i.to_le_bytes())
    }
    let len = (b.len() - 12) as u32;
    b[8..12].copy_from_slice(&len.to_le_bytes());
    b
}
fn check(style: Vec<u8>) {
    let frame = Frame::Skeleton {
        skeleton_id: 0,
        version: 0,
        cells: vec![],
        tables: vec![],
        calcs: vec![],
        series: vec![],
        nodes: vec![],
        style_ir: style.clone(),
    };
    let raw = r::encode_frame(Profile::FirstParty, &frame);
    let a = r::decode_x3rs(&raw, &mut DecodeBudget::first_party_remote().track());
    assert!(matches!(a, Ok(_) | Err(WireError::InvalidStyleIr)));
    record(32, 0, &style, &[], status(&a), &[], &[])
}
pub fn capture() {
    for p in 0..=88 {
        check(blob(&[rule(p, 0, 0, &[12, 1, 0])], &[]))
    }
    for p in [
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 16, 19, 24, 25, 28, 32, 36, 47, 49, 50, 51, 52, 53,
        58, 64, 67, 76, 80, 32768,
    ] {
        for t in [1, 2, 3, 13, 16, 17, 26, 30, 32] {
            let mut v = vec![t];
            if !matches!(t, 3 | 32) {
                v.extend(1u32.to_le_bytes())
            }
            check(blob(&[rule(p, 0, 0, &v)], &[]))
        }
    }
    for (p, n) in [
        (12, 1),
        (14, 3),
        (15, 6),
        (16, 1000),
        (17, 2),
        (23, 2),
        (26, 9),
        (40, 5),
        (44, 8),
        (60, 4),
        (62, 3),
        (65, 6),
        (66, 15),
        (74, 63),
        (84, 8),
        (86, 6),
    ] {
        for a in [0u16, n, n + 1] {
            let [l, h] = a.to_le_bytes();
            check(blob(&[rule(p, 0, 0, &[12, l, h])], &[]))
        }
    }
    for (p, t) in [
        (1, 9),
        (1, 22),
        (1, 29),
        (1, 31),
        (3, 4),
        (3, 18),
        (3, 19),
        (4, 14),
        (4, 28),
        (5, 8),
        (6, 5),
        (7, 6),
        (8, 7),
        (9, 25),
        (11, 9),
        (13, 13),
        (16, 15),
        (57, 20),
        (59, 21),
        (67, 23),
        (67, 24),
        (72, 27),
        (76, 9),
    ] {
        for a in [0u32, 1, 2, 4, 7, 11, 0x80000001, 0x7f800000] {
            let mut v = vec![t];
            let n = match t {
                15 => 0,
                5..=9 | 18 | 22 | 29 => 1,
                14 | 28 | 31 => 2,
                _ => 4,
            };
            v.extend(&a.to_le_bytes()[..n]);
            if matches!(t, 9 | 31) {
                v.extend(1f64.to_le_bytes())
            }
            if matches!(t, 19 | 22 | 23 | 24 | 27 | 28) {
                v.extend(1u32.to_le_bytes())
            }
            check(blob(&[rule(p, 0, 0, &v)], &[]))
        }
    }
    for v in [
        vec![0],
        vec![33],
        vec![10, 0, 0, 0],
        vec![10, 0, 128, 0],
        vec![11, 10],
        vec![11, 3],
        vec![3, 0],
        vec![3],
    ] {
        check(blob(&[rule(1, 0, 0, &v)], &[]));
    }
    let one = |o| rule(1, 0, o, &[3]);
    check(blob(&[], &[]));
    let mut short = one(0);
    short[0] -= 1;
    check(blob(&[short], &[]));
    check(blob(&[one(2), one(1)], &[]));
    check(blob(&[one(1), one(2)], &[]));
    for f in [0, 1, 2, 4, 8, 15, 16, 128] {
        let sub: Vec<_> = [0, 1, 2, 65537]
            .into_iter()
            .enumerate()
            .filter(|(i, _)| f & (1 << i) != 0)
            .map(|(_, x)| (x, 0))
            .collect();
        check(blob(&[rule(1, f, 1, &[3])], &sub));
    }
    for subs in [
        [(0, 0), (0, 0)],
        [(1, 0), (0, 0)],
        [(0, 1), (1, 0)],
        [(0, 0), (2, 0)],
    ] {
        check(blob(&[rule(1, 3, 0, &[3])], &subs))
    }
    for mut bytes in [blob(&[one(0)], &[]), blob(&[], &[])] {
        for i in 0..bytes.len() {
            bytes[i] ^= 255;
            check(bytes.clone());
            bytes[i] ^= 255
        }
    }
    for n in [1024, 1025] {
        check(blob(&vec![one(0); n], &[]))
    }
}

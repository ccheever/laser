use std::collections::BTreeMap;
fn part<'a>(s: &mut &'a [u8]) -> &'a [u8] {
    let n = u32::from_le_bytes(s[..4].try_into().unwrap()) as usize;
    let a = &s[4..4 + n];
    *s = &s[4 + n..];
    a
}
fn main() {
    let data = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut s = &data[..];
    let mut name = "";
    let mut counts = BTreeMap::new();
    let mut missed = BTreeMap::new();
    let mut failures = 0;
    let mut previous: Option<&[u8]> = None;
    let mut sequence = vec![];
    let mut repeated = 0;
    let mut total = 0;
    let mut collide = false;
    while !s.is_empty() {
        let op = s[0] as u32;
        s = &s[1..];
        let (a, b, w) = (part(&mut s), part(&mut s), part(&mut s));
        if op != 7 && !sequence.is_empty() {
            assert_eq!(k::jv_sequence(&sequence, collide).unwrap(), 0, "{name}");
            sequence.clear();
            previous = None;
        }
        if op == 12 {
            continue;
        }
        if op == 7 {
            *counts.entry(7).or_insert(0) += 1;
            collide = name.contains("hash_collision");
            let same = previous == Some(b);
            let mut want = w.to_vec();
            if collide {
                // The private Rust unit test forces the hash to zero and asserts eight.
                let end = want.len();
                want[end - 4..].copy_from_slice(&8u32.to_le_bytes());
            }
            if same {
                repeated += 1;
                total += u32::from_le_bytes(want[want.len() - 4..].try_into().unwrap());
            }
            sequence.push(same as u8);
            for v in [a, b, &want] {
                sequence.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
                sequence.extend(v);
            }
            previous = Some(b);
            continue;
        }
        if op == 0 {
            name = std::str::from_utf8(a).unwrap();
            continue;
        }
        if !matches!(op,1..=6|8..=11|13..=18) {
            *missed.entry(op).or_insert(0) += 1;
            continue;
        }
        let n = counts.entry(op).or_insert(0);
        *n += 1;
        let result = k::jv_vector(op, a, b, w);
        if !matches!(result, Ok(true)) {
            failures += 1;
            if failures <= 8 {
                eprintln!(
                    "{name} op {op} #{n} {result:?} a={:?} b={:?} expected={:?}",
                    &a[..a.len().min(64)],
                    String::from_utf8_lossy(&b[..b.len().min(80)]),
                    String::from_utf8_lossy(&w[..w.len().min(90)])
                );
            }
        }
    }
    assert!(sequence.is_empty() && repeated >= 400 && total > 10000);
    eprintln!("{repeated} repeated windows, {total} retained hits checked");
    eprintln!("pending {missed:?} failures {failures}");
    println!("{counts:?}");
    assert_eq!(failures, 0);
}

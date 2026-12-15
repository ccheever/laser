include!(concat!(env!("CC_WORK"), "/abi/library.rs"));
fn main() {
    let mut errors = 0;
    for s in [
        "{\u{a0}a: 1, b:\u{a0}2}",
        "{\u{2003}x\u{3000}: \u{2003}42\u{3000}}",
    ] {
        let mut d = [0; 6];
        let count = cc_counter(s.as_bytes(), &mut d).unwrap() as usize;
        let got: Vec<_> = d[..count * 3]
            .chunks_exact(3)
            .map(|p| (&s[p[0] as usize..(p[0] + p[1]) as usize], p[2]))
            .collect();
        let want: Vec<_> = s
            .split(['{', '}', ','])
            .filter_map(|field| {
                let (key, v) = field.split_once(':')?;
                Some((key.trim(), v.trim().parse::<u64>().ok()?))
            })
            .collect();
        if got != want {
            eprintln!("counter {s:?} {got:?} expected {want:?}");
            errors += 1
        }
    }
    for (before, after) in [(u64::MAX, i64::MAX as u64), (i64::MIN as u64, 0)] {
        let got = cc_delta(b"a", before, after);
        let want = std::hint::black_box(after as i64) - std::hint::black_box(before as i64);
        if got.as_ref().ok() != Some(&want) {
            eprintln!("delta {before} {after} {got:?} expected {want}");
            errors += 1
        }
    }
    for k in [[0, 0], [0, 1], [4, 4]] {
        let mut dst = [0; 14];
        let got = cc_reading(&k, &[u64::MAX, 1], &mut dst);
        if got.is_err() || dst[7] != 0 || dst[k[0] as usize] != if k[1] == 1 { u64::MAX } else { 0 }
        {
            eprintln!("sum {k:?} {got:?}");
            errors += 1;
        }
    }
    assert_eq!(errors, 0);
    let mut count = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(
            base_whitespace(c as u32).unwrap(),
            c.is_whitespace(),
            "{c:?}"
        );
        count += 1;
    }
    println!("Unicode whitespace scalars {count}");
}

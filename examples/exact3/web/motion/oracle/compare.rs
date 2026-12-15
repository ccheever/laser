include!(env!("BINDINGS"));
fn main() {
    test_buffers();
    #[cfg(browser_trace)]
    assert_eq!(test_wm_abi().unwrap(), 0);
    #[cfg(browser_trace)]
    assert_eq!(test_wm_capacity().unwrap(), 0);
    #[cfg(browser_trace)]
    assert_eq!(test_wm_owners().unwrap(), 0);
    #[cfg(browser_trace)]
    assert_eq!(test_wm_registration().unwrap(), 0);
    #[cfg(browser_trace)]
    assert_eq!(test_wm_preflight().unwrap(), 0);
    #[cfg(browser_trace)]
    assert_eq!(test_wm_math_limits().unwrap(), 0);
    #[cfg(browser_trace)]
    assert_eq!(test_wm_audit_state().unwrap(), 0);
    let mut edges = [0.; 2048];
    let mut s = vec![0; 16384];
    let mut b = vec![0; 32768];
    let mut serial = 1;
    for (i, line) in std::fs::read_to_string(std::env::args().nth(1).unwrap())
        .unwrap()
        .lines()
        .enumerate()
    {
        let (meta, words) = line.split_once('|').unwrap();
        let mut h = meta.split(' ');
        let n = h.next().unwrap().parse::<usize>().unwrap();
        let m = h.next().unwrap().parse::<usize>().unwrap();
        let text = h.next().unwrap();
        let t = (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>();
        let w = words
            .split_whitespace()
            .map(|x| u64::from_str_radix(x, 16).unwrap())
            .collect::<Vec<_>>();
        let (a, expected) = w.split_at(n);
        let got = wm_call(&mut s, a, &t, &mut b, &mut edges)
            .unwrap_or_else(|e| panic!("row {} {e:?}", i + 1)) as usize;
        if a[0] == 0 {
            s[1] = serial
        }
        serial = s[1];
        let same = |i: usize, x: u64, y: u64| {
            let number = match a[0] {
                10 => i >= 2,
                11 => i >= 3,
                15 | 18 | 19 | 21 | 22 | 23 | 35 => i > 0,
                33..=37 => i > 0 && (i - 1) % 12 >= 6,
                _ => false,
            };
            x == y || (number && f64::from_bits(x).is_nan() && f64::from_bits(y).is_nan())
        };
        if got != m || (0..got).any(|i| !same(i, b[i], expected[i])) {
            let j = b
                .iter()
                .zip(expected)
                .enumerate()
                .position(|(i, (x, y))| !same(i, *x, *y))
                .unwrap_or(got.min(m));
            let (x, y) = (b[j], expected.get(j).copied().unwrap_or_default());
            panic!(
                "row {} op {} got len {got} expected {m} word {j} got {x:x} {} expected {y:x} {}",
                i + 1,
                a[0],
                f64::from_bits(x),
                f64::from_bits(y)
            )
        }
    }
}

// Exercise the private storage protocol with exact-size and short loans.
// The Rust API has no way to supply these capacities.
fn test_buffers() {
    const HEADER: usize = 128;
    const ROW: usize = 2016;
    const SLOT: usize = 400;
    const Q: usize = HEADER + 16;
    let mut edges = [0.; 2048];
    let mut s = vec![0; 16384];
    let mut b = [0; 256];
    let mut a = [0; 17];
    assert_eq!(
        wm_call(&mut s, &a[..16], b"", &mut b, &mut edges).unwrap(),
        u32::MAX
    );
    assert_eq!(
        wm_call(&mut s, &a, b"", &mut b[..1], &mut edges).unwrap(),
        u32::MAX
    );
    assert_eq!(wm_call(&mut s, &a, b"", &mut b, &mut edges).unwrap(), 1);
    a[0] = 3;
    a[1] = 7;
    a[4] = 42f64.to_bits();
    assert_eq!(wm_call(&mut [], &a, b"", &mut b, &mut edges).unwrap(), 0);
    assert_eq!(b[..2], [128, 256]);
    assert_eq!(wm_call(&mut s, &a, b"", &mut b, &mut edges).unwrap(), 1);
    assert_eq!(s[0], 1);
    assert_eq!(s[Q + 4 * SLOT + 1], 42f64.to_bits());
    assert_eq!(
        wm_call(&mut s[..HEADER], &a, b"", &mut b, &mut edges).unwrap(),
        0
    );
    assert_eq!(b[..2], [(HEADER + ROW) as _, 256]);
    a[0] = 22;
    a[3] = 4;
    assert_eq!(wm_call(&mut s, &a, b"", &mut b, &mut edges).unwrap(), 5);
    a[3] = 0;
    assert_eq!(wm_call(&mut s, &a, b"", &mut b, &mut edges).unwrap(), 1);
    assert_eq!(b[0], 0);
    a[0] = 4;
    s[Q + 4 * SLOT + 35] = 91;
    s[Q + 4 * SLOT + 31] = 2;
    s[Q + 4 * SLOT + 112] = 3;
    s[Q + 4 * SLOT + 253] = 4;
    assert_eq!(wm_call(&mut s, &a, b"", &mut b, &mut edges).unwrap(), 1);
    assert_eq!(
        (
            s[Q + 4 * SLOT],
            s[Q + 4 * SLOT + 31],
            s[Q + 4 * SLOT + 112],
            s[Q + 4 * SLOT + 253]
        ),
        (0, 2, 3, 0)
    );
    assert_eq!(s[Q + 4 * SLOT + 35], 91);
    a[0] = 5;
    a[1] = 8;
    assert_eq!(wm_call(&mut s, &a, b"", &mut b, &mut edges).unwrap(), 1);
    assert_eq!(s[0], 1);
    a[0] = 18;
    s[Q + 11] = 1;
    s[Q] = 1;
    b[17] = 77;
    a[0] = 23;
    a[1] = 7;
    assert_eq!(wm_call(&mut s, &a, b"", &mut b, &mut edges).unwrap(), 17);
    assert_eq!(b[17], 77);
    a[0] = 18;
    a[1] = 8;
    s[Q + SLOT + 25] = 1;
    assert_eq!(
        wm_call(&mut s[..HEADER + ROW], &a, b"", &mut b, &mut edges).unwrap(),
        0
    );
    assert_eq!(wm_call(&mut s, &a, b"", &mut b, &mut edges).unwrap(), 0);
    assert_eq!(b[..2], [2144, 15634]);
    s[Q + 11] = 0;
    s[Q + SLOT + 25] = 0;
    s[58] = 6;
    s[59] = 6;
    for op in [5, 33, 37] {
        a[0] = op;
        assert_eq!(wm_call(&mut s, &a, b"", &mut b, &mut edges).unwrap(), 0);
        assert_eq!(b[..2], [if op == 33 { 4050 } else { 3872 }, 4321]);
    }
    a[0] = 31;
    a[1] = 7;
    assert_eq!(
        wm_call(&mut s[..3872], &a, b"tap;pan", &mut b, &mut edges).unwrap(),
        0
    );
    assert_eq!(
        wm_call(&mut s[..3872], &a, b"tap;pan", &mut b, &mut edges[..9]).unwrap(),
        u32::MAX - 1
    );
    assert_eq!(b[0], 10);
    assert_eq!(
        wm_call(&mut s[..3872], &a, b"tap;pan", &mut b, &mut edges[..10]).unwrap(),
        0
    );
    assert_eq!(b[..2], [5232, 257]);
    for count in [255u32, 256, 257, 300] {
        let dsl = vec!["tap"; count as usize].join(";");
        assert_eq!(
            wm_call(&mut s[..3872], &a, dsl.as_bytes(), &mut b, &mut edges).unwrap(),
            0
        );
        let expected = 3872 + 144 + count.min(256) * 608 + count.saturating_sub(256) * 8;
        assert_eq!(b[..2], [u64::from(expected), 257]);
    }
    a[1] = 8;
    a[0] = 30;
    assert_eq!(
        wm_call(&mut s[..3872], &a, b"", &mut b, &mut edges).unwrap(),
        0
    );
    assert_eq!(b[..2], [6640, 256]);
    a[0] = 0;
    assert_eq!(
        wm_call(&mut s[..HEADER], &a, b"", &mut b, &mut edges).unwrap(),
        1
    );
    for op in [7, 10, 17, 22, 23, 29, 38] {
        a[0] = op;
        assert_eq!(wm_call(&mut s, &a, b"", &mut b, &mut edges).unwrap(), 1);
        assert_eq!(b[0], u64::from(op == 7));
        assert_eq!(s[0], 0);
    }
    for op in [1, 2, 3, 6, 30, 31] {
        a[0] = op;
        a[1] = op;
        let mut reply = [0; 257];
        assert_ne!(wm_call(&mut s, &a, b"", &mut reply, &mut edges).unwrap(), 0);
        assert_eq!(
            s[0],
            match op {
                1 => 1,
                2 => 2,
                3 => 3,
                6 => 4,
                30 => 5,
                _ => 6,
            }
        );
    }
}

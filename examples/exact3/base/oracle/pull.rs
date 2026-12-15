include!("pull_cases.rs");
fn main() {
    full();
    let mut g = Seed(8049);
    let mut state = [0; 8];
    let mut count = 0;
    let mut run = |s: &[u8]| {
        let tag = base_read_number(s, 0, &mut state).unwrap();
        match serde_json::from_slice::<serde_json::Value>(s) {
            Ok(serde_json::Value::Number(n)) => {
                let bits = u64::from(state[5]) | (u64::from(state[6]) << 32);
                assert_eq!(
                    (tag, bits),
                    number_answer(&n),
                    "{:?}",
                    String::from_utf8_lossy(s)
                );
                assert_eq!(state[0] as usize, s.len());
            }
            Err(e) => assert_eq!((tag, state[0] as usize), json_error(s, &e), "{e}"),
            _ => unreachable!(),
        }
        count += 1;
    };
    for s in numeric_cases() {
        run(&s);
    }
    for i in 0..1_000_000 {
        let n = g.next();
        let e = (g.next() % 800) as i32 - 415;
        let sign = if i % 2 == 0 { "" } else { "-" };
        let s = match i % 7 {
            0 => format!("{sign}{n}"),
            1 => format!("{sign}{n}.{}e{e}", g.next()),
            2 => format!("{sign}0.{}{}e{e}", "0".repeat(i % 328), n),
            3 => format!("{sign}{n}{}e{e}", g.next()),
            4 => format!("{sign}{n}e+{}", g.next()),
            5 => format!("{sign}{}.{}E{e}", n % 100000, g.next()),
            _ => format!("{sign}{}e-{n}", g.next()),
        };
        run(s.as_bytes());
    }
    for s in [
        format!("1{}e-1000000", "9".repeat(1_000_000)),
        format!("-0.{}1e1000001", "0".repeat(1_000_000)),
        format!("1e-{}", "9".repeat(1_000_000)),
    ] {
        run(s.as_bytes());
    }
    println!("{count} numeric vectors including three million-digit inputs");
}

fn full() {
    let mut count = 0;
    let mut events = 0;
    let mut refused = 0;
    documents(|s| {
        let mut st = [0; 135];
        match serde_json::from_slice::<serde_json::Value>(s) {
            Ok(_) => {
                for (expected, lo, hi, bits) in ranges(s) {
                    let tag = base_pull(s, &mut st).unwrap();
                    assert_eq!(
                        (tag, st[3] as usize, st[4] as usize),
                        (expected, lo, hi),
                        "{s:?}"
                    );
                    if (9..=11).contains(&tag) {
                        assert_eq!(u64::from(st[5]) | (u64::from(st[6]) << 32), bits);
                    }
                    events += 1;
                }
                assert_eq!(base_pull(s, &mut st).unwrap(), 0);
            }
            Err(e) => {
                let want = json_error(s, &e);
                let mut tag = 0;
                for _ in 0..=s.len() {
                    tag = base_pull(s, &mut st).unwrap();
                    if tag == 0 || tag >= 16 {
                        break;
                    }
                }
                assert_eq!((tag, st[0] as usize), want, "{e} {s:?}");
                assert_eq!(tag, base_pull(s, &mut st).unwrap());
                refused += 1;
            }
        }
        count += 1;
    });
    println!("{count} documents, {refused} exact errors, {events} events including EOF");
}

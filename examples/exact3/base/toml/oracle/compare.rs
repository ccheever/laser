include!("cases.rs");
mod k {
    include!(env!("BINDINGS"));
}
fn check(s: &[u8], t: &[u8], e: &[u32], n: usize, v: &Value) -> bool {
    let r = &e[n..n + 13];
    let bits = r[8] as u64 | (r[9] as u64) << 32;
    let a = r[5] as usize;
    let b = r[6] as usize;
    let mut child = r[10] as usize;
    match v {
        Value::String(x) => r[0] == 14 && &t[a..a + r[7] as usize] == x.as_bytes(),
        Value::Float(x) => r[0] == 8 && bits == x.to_bits(),
        Value::Integer(x) => r[0] == 7 && bits == *x as u64,
        Value::Boolean(x) => r[0] == 9 && bits == *x as u64,
        Value::Datetime(x) => {
            (10..=13).contains(&r[0])
                && std::str::from_utf8(&s[a..b]).unwrap().parse().ok() == Some(*x)
        }
        Value::Table(x) => {
            if !(1..=4).contains(&r[0]) {
                return false;
            }
            for _ in 0..x.len() {
                if child == 0 || e[child + 1] as usize != n {
                    return false;
                }
                let start = e[child + 2] as usize;
                let name = &t[start..start + e[child + 4] as usize];
                let Some(v) = x.get(std::str::from_utf8(name).unwrap()) else {
                    return false;
                };
                if k::base_toml_get(e, t, n as u32, name).unwrap() as usize != child
                    || !check(s, t, e, child, v)
                {
                    return false;
                }
                child = e[child + 11] as usize;
            }
            child == 0
        }
        Value::Array(x) => {
            if !matches!(r[0], 5 | 6) {
                return false;
            }
            for v in x {
                if child == 0 || e[child + 1] as usize != n || !check(s, t, e, child, v) {
                    return false;
                }
                child = e[child + 11] as usize;
            }
            child == 0
        }
    }
}
fn main() {
    let count = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut bad = 0;
    for cases in [fixtures(), boundaries(), fuzz(count), corpus_fuzz(500000)] {
        let mut fails = 0;
        let mut valid = 0;
        for (name, s) in &cases {
            let mut e = vec![u32::MAX; 13 * (s.len() + 1)];
            let mut t = vec![0xab; s.len()];
            let actual =
                k::base_toml(s, &mut e, &mut t).unwrap_or_else(|err| panic!("{name} {err:?}"));
            let expected = answer(s);
            let ok = match &expected {
                Ok(v) => {
                    valid += 1;
                    actual > 0 && check(s, &t, &e[..actual as usize], 0, v)
                }
                Err(want) => actual == *want,
            };
            if !ok {
                let msg = std::str::from_utf8(s)
                    .ok()
                    .and_then(|doc| toml::from_str::<Value>(doc).err())
                    .map(|err| err.message().to_owned())
                    .unwrap_or_default();
                println!(
                    "{name} got {actual} want {:?} {msg} {:?}",
                    expected.as_ref().map(|_| 0),
                    String::from_utf8_lossy(s)
                );
                fails += 1;
            }
        }
        println!("cases {} valid {valid} mismatch {fails}", cases.len());
        bad += fails;
    }
    assert_eq!(bad, 0);
}

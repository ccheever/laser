use super::*;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn at(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }
    fn mutate(&mut self, b: &mut Vec<u8>, alphabet: &[u8]) {
        for _ in 0..self.at(5) {
            let i = self.at(b.len() + 1);
            let c = alphabet[self.at(alphabet.len())];
            match self.at(5) {
                0 if i < b.len() => {
                    b.remove(i);
                }
                1 => b.insert(i, c),
                2 => b.truncate(i),
                _ if i < b.len() => b[i] = c,
                _ => b.push(c),
            }
        }
    }
}
pub(super) fn compare_decode<const N: usize>(s: &str) -> bool {
    let a = decode::<N>(s);
    let mut v = [0; N];
    let b = xtc::xtc_release_decode(s.as_bytes(), &mut v)
        .unwrap()
        .then_some(v);
    assert_eq!(a, b, "decode {s:?}");
    a.is_some()
}
pub fn run() {
    let seed = 0x7472616e73706f72u64;
    let mut rng = Rng(seed);
    let ascii: Vec<u8> = (0..128).collect();
    let all: Vec<u8> = (0..=255).collect();
    let mut counts = [0; 12];
    let mut paths = Rng(seed);
    let mut ticks = Rng(seed);
    let host = "aarch64-apple-darwin";
    let h = "ac".repeat(32);
    let record = serde_json::to_vec(&json!({"commit":"test","hash":h,
       "archive_bytes":536870912,"target":host,"parts":{"browser":[h,1]}}))
    .unwrap();
    let other = serde_json::to_vec(
        &json!({"commit":"test","hash":h,"tree":null,"version":"1.0.0",
       "archive_bytes":1,"target":host,"parts":{"web-bake":{"hash":h,"archive_bytes":2}}}),
    )
    .unwrap();
    let (head, key) = signed("x86_64-pc-windows-msvc", 1, 0);
    let valid = serde_json::to_vec(&head).unwrap();
    let mut altered = head.clone();
    altered.signature.clear();
    let partial = serde_json::to_vec(&altered).unwrap();
    let mut s = vec![];
    for i in 0..1_000_000 {
        let mut path = [0u8; 48];
        let n = paths.at(path.len() + 1);
        for byte in &mut path[..n] {
            *byte = b"///...ab\x00\xff"[paths.at(10)];
        }
        counts[11] += parents::compare(&path[..n], false) as usize;
        use std::time::Duration;
        let seconds = ticks.next();
        let nanos = ticks.at(1_000_000_000) as u32;
        let now = Duration::new(seconds, nanos);
        let end = match i % 6 {
            0 => None,
            1 => Some(now),
            2 => Some(Duration::new(seconds.saturating_add(1), 0)),
            3 => Some(Duration::new(seconds, ticks.at(1_000_000_000) as u32)),
            _ => Some(Duration::new(ticks.next(), ticks.at(1_000_000_000) as u32)),
        };
        let expected = end.and_then(|v| v.checked_sub(now));
        assert_eq!(driver::clock_left(end, now), expected, "remaining {i}");
        counts[10] += expected.is_some() as usize;
        s.clear();
        // Most draws exercise the decoder without paying for a curve
        // multiplication. Periodically exercise a full valid or damaged head.
        if i % 8192 == 0 {
            s.extend(&valid);
        } else {
            if i % 4096 == 0 {
                s.extend(&valid);
            } else {
                s.extend(&partial);
            }
            rng.mutate(&mut s, &all);
        }
        counts[7] += compare_head(&s, &key, false) as usize;
        s.clear();
        s.extend(if i % 2 == 0 { &record } else { &other });
        rng.mutate(&mut s, &all);
        let expected = match i % 5 {
            0 => Some("unknown"),
            1 => Some(host),
            _ => None,
        };
        counts[8] += compare_record(
            &s,
            if i % 13 == 0 { "Test" } else { "test" },
            expected,
            false,
        ) as usize;
        s.clear();
        let first = if i % 5 == 0 {
            "PUBLIC KEY"
        } else {
            "CERTIFICATE"
        };
        s.extend(format!("-----BEGIN {first}-----\n").bytes());
        let n = rng.at(35);
        for _ in 0..n {
            let bank = b"ABCDEFabcdef//+= \r\n098";
            s.push(bank[rng.at(bank.len())]);
        }
        s.extend(format!("\n-----END {first}-----").bytes());
        if i % 7 == 0 {
            s.extend(b"\n-----BEGIN CERTIFICATE-----\rYQ==\r-----END CERTIFICATE-----");
        }
        rng.mutate(&mut s, &all);
        counts[9] += pem::compare(&s, false) as usize;
        s.clear();
        let cores = [
            "1.0.0",
            "0.1.2",
            "01.1.0",
            "0.0.0-rc+4.0",
            "1.2.3+build",
            "1.2.3-",
            "1.2.3-a.b.0",
        ];
        s.extend(cores[rng.at(cores.len())].as_bytes());
        if i % 5 == 0 {
            s.extend(std::iter::repeat_n(b'x', rng.at(70)));
        }
        rng.mutate(&mut s, &ascii);
        let value = std::str::from_utf8(&s).unwrap();
        let ok = release::is_valid_semver_label(value);
        assert_eq!(
            ok,
            xtc::xtc_release_is_valid_semver_label(&s).unwrap(),
            "label {i} {value:?}"
        );
        counts[0] += ok as usize;
        let schemes = ["http://", "https://", "file:/", "HTTPS://"];
        let hosts = [
            "a",
            "127.0.0.1",
            "[::1]",
            "a.b:65535",
            "-a",
            "localhost:8080",
            "a@b",
            "[::ffff:0.0.0.0]",
        ];
        let suffix = ["/", "/a%20b", "?q", "/a/./b", "#", "//", "/path"];
        s.clear();
        for value in [schemes[rng.at(4)], hosts[rng.at(8)], suffix[rng.at(7)]] {
            s.extend(value.as_bytes());
        }
        rng.mutate(&mut s, &ascii);
        let value = std::str::from_utf8(&s).unwrap();
        let allow = i % 2 != 0;
        let a = view(http::validate_origin_url(value, allow));
        assert_eq!(
            a,
            view(driver::origin(value, allow)),
            "origin {i} {value:?} {allow}"
        );
        counts[1] += a.is_ok() as usize;
        s.clear();
        if i % 3 == 0 {
            s.push(b'+');
        }
        s.extend(rng.at(65000).to_string().as_bytes());
        rng.mutate(&mut s, &all);
        let raw = OsStr::from_bytes(&s);
        let a = view(stock_timeout(Some(raw.to_owned())));
        assert_eq!(a, view(driver::timeout(Some(raw))), "timeout {i} {raw:?}");
        counts[2] += a.is_ok() as usize;
        for (which, size) in [(3, 64), (4, 128), (5, 40)] {
            s.clear();
            for _ in 0..size {
                s.push(b"0123456789abcdef"[rng.at(16)]);
            }
            rng.mutate(&mut s, &ascii);
            let v = std::str::from_utf8(&s).unwrap();
            let ok = match which {
                3 => compare_decode::<32>(v),
                4 => compare_decode::<64>(v),
                _ => {
                    let stock =
                        view(release::commit_path(v).map(|p| p.to_str().unwrap().to_owned()));
                    assert_eq!(stock, view(driver::name(1, v)), "commit {i} {v:?}");
                    stock.is_ok()
                }
            };
            counts[which] += ok as usize;
        }
        let n = rng.at(12);
        let mut h = match i % 9 {
            0 => b"18446744073709551615".to_vec(),
            1 => b"18446744073709551616".to_vec(),
            2 => format!(" \t00{n}\t").into_bytes(),
            3 => vec![i as u8],
            _ => n.to_string().into_bytes(),
        };
        rng.mutate(&mut h, &all);
        let mut headers = vec![h];
        if i % 3 == 0 {
            headers.push(rng.at(12).to_string().into_bytes())
        }
        if i % 4 == 0 {
            headers.push(headers[0].clone())
        }
        let limit = if i % 11 == 0 {
            u64::MAX
        } else {
            rng.at(15) as u64
        };
        let status = if i % 8 == 0 { rng.at(600) as u16 } else { 200 };
        counts[6] += response(status, &headers, &[1; 12][..n], limit, false) as usize;
    }
    for (kind, ok) in [
        "label", "origin", "timeout", "decode32", "decode64", "commit", "headers", "head",
        "record", "pem", "remaining", "root_path",
    ]
    .iter()
    .zip(counts)
    {
        assert!(ok > 0 && ok < 1_000_000);
        println!(
            "{}",
            json!({"kind":kind,"seed":seed,"ok":ok,"refused":1_000_000-ok})
        );
    }
}

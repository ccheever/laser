mod laser {
    include!(env!("CE_URL_BINDINGS"));
}

struct Sequence(u32);
impl Sequence {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as usize) % n
    }
    fn pick<'a>(&mut self, options: &[&'a str]) -> &'a str {
        options[self.next(options.len())]
    }
    fn url(&mut self, i: usize) -> String {
        use std::fmt::Write;
        let mut s = self
            .pick(&[
                "/",
                "/item/",
                "/item/",
                "/item/",
                "/item/",
                "/other/",
                "/%69tem/",
                "./",
                "//",
                "https://example.test/",
                "",
                "/item/../item/",
            ])
            .to_owned();
        if i % 4096 == 0 {
            s.push_str(&"x".repeat([255, 256, 1024, 2047, 2048, 4095, 4096, 4097][(i / 4096) % 8]));
        } else {
            for _ in 0..self.next(5) {
                match self.next(10) {
                    0 => write!(s, "%{:02X}", self.next(256)).unwrap(),
                    1 => write!(s, "%{:02x}", self.next(256)).unwrap(),
                    2 => s.push(self.next(128) as u8 as char),
                    3 => s.push_str(self.pick(&[
                        "",
                        "/",
                        "?",
                        "%",
                        "%0",
                        "%g0",
                        "%2F",
                        "%5c",
                        "%00",
                        "%7f",
                        "%C0%80",
                        "%ED%A0%80",
                        "%F4%90%80%80",
                        "#",
                        "&",
                        "\\",
                    ])),
                    4 => s.push_str(self.pick(&[
                        ".",
                        "..",
                        "%2e",
                        "%2e%2E",
                        "%E2%9C%93",
                        "é",
                        "🌱",
                        "%F0%9F%8C%B1",
                        "é\r\n",
                        "a+b",
                        "a b",
                        "!~",
                        "+",
                        ":",
                    ])),
                    _ => write!(s, "{}", self.next(1_000_000)).unwrap(),
                }
            }
        }
        let count = self.next(4);
        for j in 0..count {
            s.push(if j == 0 { '?' } else { '&' });
            s.push_str(self.pick(&["", "q", "q", "id", "%71", "%", "%20", "a+b"]));
            if self.next(3) != 0 {
                s.push('=');
                s.push_str(self.pick(&["", "a=b", "%", "42", "%ff", "+", "a b", "%2F"]));
            }
        }
        s.push_str(self.pick(&["", "", "", "#", "#a", "#%ff", "#a#b", "#%23", "#x?b", "#+x"]));
        s
    }
}

fn value(a: &[u32], at: u32) -> String {
    let n = at as usize;
    let bytes = a[n + 1..n + 1 + a[n] as usize]
        .iter()
        .map(|&x| u8::try_from(x).unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

// The CoreEngine entry accepts a byte loan. Exercise that boundary
// separately because canonical_url itself takes a valid Rust string.
fn admission(i: usize, url: &str) -> usize {
    let mut raw = url.as_bytes().to_vec();
    let at = (i >> 8) % (raw.len() + 1);
    match (i >> 8) % 4 {
        0 => raw.insert(at, i as u8),
        1 => raw.truncate(at),
        2 => raw.extend_from_slice(&[0xF0, i as u8, 0x80, 0x80]),
        _ => {}
    }
    let routes = i & 1 != 0;
    let router = i & 2 != 0;
    let opened = i & 4 != 0;
    let expected = match std::str::from_utf8(&raw) {
        Err(_) => 0,
        Ok(_) if routes && router => {
            if opened {
                5
            } else {
                4
            }
        }
        Ok("/") => {
            if opened {
                3
            } else {
                2
            }
        }
        Ok(_) => 1,
    };
    let actual = laser::ce_open(routes, router, opened, &raw)
        .unwrap_or_else(|e| panic!("case {i} on {raw:?} trapped {e:?}"));
    assert_eq!(actual, expected, "admission case {i} on {raw:?}");
    expected as usize
}

fn compare(plan: &exact_plan::Plan, words: &[u32]) {
    let mut draw = Sequence(0x71d89b55);
    let mut counts = [0usize; 12];
    let mut opens = [0usize; 6];
    let mut a = vec![0u32; words.len() + 4096];
    let reasons = [
        "",
        "Table",
        "Syntax",
        "Escape",
        "Utf8",
        "UnknownRoute",
        "UnknownParameter",
        "Duplicate",
        "Missing",
        "Type",
        "Placement",
        "Limit",
    ];
    for i in 0..1_000_000 {
        let s = draw.url(i);
        opens[admission(i, &s)] += 1;
        let reference = match exact_core_route::canonical_url(plan, Some(&s)) {
            Ok(text) => (String::new(), text, String::new()),
            Err(e) => (format!("{:?}", e.reason), e.detail, e.fix.to_owned()),
        };
        let result = loop {
            let p = laser::cr_canonical(words, s.as_bytes(), 0, b"", &mut a)
                .unwrap_or_else(|e| panic!("case {i} on {s:?} trapped {e:?}"));
            if a[1] == 0 {
                break p;
            }
            assert!(a.len() < 1 << 22, "case {i} on {s:?} did not fit");
            a.resize(a.len() * 2, 0);
        };
        let code = a[2] as usize;
        let actual = if code == 0 {
            (String::new(), value(&a, result), String::new())
        } else {
            (reasons[code].to_owned(), value(&a, a[3]), value(&a, a[4]))
        };
        assert_eq!(actual, reference, "case {i} on {s:?}");
        counts[code] += 1;
    }
    println!("{}", serde_json::json!([counts, opens]));
}

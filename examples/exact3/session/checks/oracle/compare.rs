// Differential generator for the three byte-consuming entry points.
use exact_session::request_json::{matches_request, parse_expected, Body, Error};
mod pack;
use serde_json::Value;
mod encoded;
mod k {
    include!(env!("SES_BINDINGS"));
}
const ATOMS: &[&str] = &[
    "null",
    "true",
    "false",
    "0",
    "-0",
    "0.1",
    "1.02e-8",
    "9007199254740993",
    "1e-9223372036854775808",
    "1e9223372036854775808",
    "1e-9223372036854775809",
    "10e9223372036854775807",
    "0e+999999999999999999999999",
    "\"\"",
    "\"é\"",
    "[]",
    "{}",
    "0.",
    "01",
    "t",
    "n",
    "false?",
    "[",
    "-",
    "1e",
    "1E+",
    r#""\ud83c\udfa8""#,
    r#""\udfff""#,
    r#""\ud800""#,
    r#""\u+012""#,
    "\n\t",
    "\"\\\n\"",
    "ζ",
    "\0",
];
const PARTS: &[&str] = &[
    "",
    "é",
    "🎨",
    "β",
    "\n",
    "\0",
    "\t",
    "\r",
    "\u{301}",
    "\u{200d}",
    "\u{a0}",
    "'",
    "/",
    r#"\n"#,
    r#"\u000a"#,
    r#"\""#,
    r#"\\"#,
    r#"\ud834\udd1e"#,
    r#"\uDFFF"#,
    r#"\ud800"#,
    r#"\u0000"#,
    r#"\ud800\q"#,
    r#"\u123"#,
    r#"\u"#,
    r#"\x"#,
    r#"\u00q0"#,
    r#"\t"#,
    "ab",
];
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }
    fn pick(&mut self, options: &[&'static str]) -> &'static str {
        options[self.next() % options.len()]
    }
    fn value(&mut self, i: usize) -> String {
        let a = self.pick(ATOMS);
        let b = self.pick(ATOMS);
        let p = self.pick(PARTS);
        let q = self.pick(PARTS);
        let n = self.next();
        let k = char::from_u32((n % 0x110000) as u32).unwrap_or('a');
        let mut v = match i % 18 {
            0 => format!(r#"{{"k":{n},"{p}":{a},"z":{b}}}"#),
            1 => format!(" \n[{a}, [{b},{{}}]]\t"),
            2 => format!(r#""{p}{q}""#),
            3 => format!(r#"{{"{k}":1,"{k}":2}}"#),
            4 => format!("-{n}.00{}000E+{}", self.next(), self.next()),
            5 => format!("0.{}{n}e-{}", "0".repeat(n % 20), self.next()),
            6 => format!(r#"{{"\u0061":{n},"a":{a}}}"#),
            7 => format!(r#""a\u{:04x}\u{:04x}""#, n & 65535, self.next() & 65535),
            8 => format!("{k}{a}"),
            9 => format!("\"x{}z\"", char::from((n % 32) as u8)),
            10 => format!(r#"{{"b":{n},"a":{{"k":[null, true]}},"c":-0}}"#),
            11 => format!("{}{}{}", self.pick(ATOMS), p, q),
            12 => format!("{}{}{}", "[".repeat(n % 9), a, "]".repeat(n % 10)),
            13 => format!(r#"{{"{p}":true,"{q}":false}}"#),
            14 => format!("\"{k}{p}{k}\""),
            15 => format!("{a}{b}"),
            16 => format!("{}.{:019}e{}", n, self.next(), self.next() as i64),
            _ => format!("[{n},true,null,{{\"z\":{n}}}]"),
        };
        if i % 7 == 0 {
            let at = self.next() % (v.len() + 1);
            if v.is_char_boundary(at) {
                v.truncate(at);
            }
        }
        if i % 5003 == 0 {
            let depth = 127 + i % 5;
            v = format!("{}{n}{}", "[".repeat(depth), "]".repeat(depth));
        }
        v
    }
}

// Compare every returned field with the stock typed value, independently
// of the canonical packet check. The caller validates sibling exhaustion.
fn view(input: &str, t: &[u64], data: &[u8], pos: u64, key: &str, expected: &Body) -> u64 {
    use serde_json::Value;
    let mut row = k::SesBody::default();
    let mut links = [0; 2];
    assert!(
        k::ses_checks_node(t, data, pos, &mut row, &mut links).unwrap(),
        "{input:?}"
    );
    let [span, next] = links;
    let k::SesBody {
        tag,
        first,
        count,
        scale,
    } = row;
    let (first, count) = (u64::from(first), u64::from(count));
    let bytes = |a: u64, n: u64| &data[a as usize..(a + n) as usize];
    assert_eq!(
        bytes(span >> 32, span as u32 as u64),
        key.as_bytes(),
        "{input:?}"
    );
    match expected {
        Body::Scalar(Value::Null) => assert_eq!(tag, 0, "{input:?}"),
        Body::Scalar(Value::Bool(v)) => assert_eq!(tag, 1 + u32::from(*v), "{input:?}"),
        Body::Scalar(Value::String(v)) => {
            assert_eq!(tag, 3, "{input:?}");
            assert_eq!(bytes(first, count), v.as_bytes(), "{input:?}");
        }
        Body::Number(v, e) => {
            assert_eq!((tag, scale), (4, *e), "{input:?}");
            assert_eq!(bytes(first, count), v.as_bytes(), "{input:?}");
        }
        Body::Array(items) => {
            assert_eq!((tag, count as usize), (5, items.len()), "{input:?}");
            let mut child = first;
            for item in items {
                child = view(input, t, data, child, "", item);
            }
            assert_eq!(child, 0, "{input:?}");
        }
        Body::Object(items) => {
            assert_eq!((tag, count as usize), (6, items.len()), "{input:?}");
            let mut child = first;
            for (key, item) in items {
                child = view(input, t, data, child, key, item);
            }
            assert_eq!(child, 0, "{input:?}");
        }
        _ => unreachable!(),
    }
    next
}

fn main() {
    // The pinned toolchain defines str::Debug, including the first
    // grapheme rule. Exercise the table through the public K formatter.
    let mut scalars = 0;
    let mut out = [0; 64];
    for ch in char::MIN..=char::MAX {
        for s in [ch.to_string(), format!("a{ch}")] {
            let expected = format!("answer fetch {s:?}");
            let n = k::ses_fault_word(9, s.as_bytes(), 0, false, 0, &mut out).unwrap();
            assert_eq!(
                n as usize,
                expected.len(),
                "length U+{:04X} {s:?}",
                ch as u32
            );
            assert_eq!(
                &out[..n as usize],
                expected.as_bytes(),
                "U+{:04X} {s:?}",
                ch as u32
            );
        }
        scalars += 1;
    }
    let mut rng = Rng(0xBEEF00D);
    let mut t = [0; 4096];
    let mut data = [0; 512];
    let mut dst = [0; 4096];
    let mut want = Vec::new();
    let mut other = Vec::new();
    let mut counts = [0usize; 3];
    let mut pairs = [0usize; 3];
    let mut observed = 0;
    for i in 0..1_000_000 {
        let v = rng.value(i);
        want.clear();
        let (tag, value) = match Body::parse(&v) {
            Ok(b) => {
                pack::pack(&b, &mut want);
                (0, Some(b))
            }
            Err(e) => {
                want.extend(e.to_string().as_bytes());
                (if matches!(e, Error::Invalid(_)) { 1 } else { 2 }, None)
            }
        };
        counts[tag] += 1;
        let got = k::ses_body_parse(v.as_bytes(), false, &mut t, &mut data, &mut dst).unwrap();
        assert_eq!(
            (got, &dst[..want.len()]),
            (((tag as i64) << 32) + want.len() as i64, want.as_slice()),
            "parse {i}: {v:?}"
        );
        if let Some(b) = &value {
            assert_eq!(
                encoded::pack(b),
                want,
                "numeric and structural packet {i}: {v:?}"
            );
            assert_eq!(view(&v, &t, &data, 7, "", b), 0, "{i}: {v:?}");
        } else {
            let mut message = [0; 4096];
            let mut stored = k::SesBodyError::default();
            assert!(k::ses_checks_error(got, &dst, &mut message, &mut stored).unwrap());
            assert_eq!(stored.error.message, 1, "{i}: {v:?}");
            assert_eq!(stored.size as usize, want.len(), "{i}: {v:?}");
            let kind = stored.error.tag;
            assert_eq!(kind as usize, tag, "error {i}: {v:?}");
            dst[..want.len()].fill(0);
            let chunk = k::ses_checks_chunk(kind, &message[..want.len()], &mut dst).unwrap();
            assert_eq!(
                (chunk, &dst[..want.len()]),
                (want.len() as i64, want.as_slice()),
                "chunk {i}: {v:?}"
            );
            dst[..want.len()].fill(0);
            let n = k::ses_checks_display(kind, &message[..want.len()], &mut dst).unwrap();
            assert_eq!(
                (n, &dst[..want.len()]),
                (want.len() as i64, want.as_slice()),
                "display {i}: {v:?}"
            );
        }
        let text = (i % 59 != 0).then_some(v.as_str());
        other.clear();
        let status = match parse_expected(text) {
            Ok(Some(b)) => {
                pack::pack(&b, &mut other);
                0
            }
            Ok(None) => 0,
            Err(e) => {
                other.extend(e.as_bytes());
                tag
            }
        };
        let got = k::ses_parse_expected(v.as_bytes(), text.is_some(), &mut t, &mut data, &mut dst)
            .unwrap();
        assert_eq!(
            (got, &dst[..other.len()]),
            (
                ((status as i64) << 32) + other.len() as i64,
                other.as_slice()
            ),
            "expected {i}: {v:?}"
        );
        let expected = match i % 13 {
            0 => None,
            1 => Some(Body::parse("null").unwrap()),
            _ => Some(value.unwrap_or_else(|| Body::parse("[]").unwrap())),
        };
        want.clear();
        if let Some(b) = &expected {
            pack::pack(b, &mut want);
        }
        let mut bytes = v.as_bytes().to_vec();
        if i % 11 == 0 {
            let at = rng.next() % (bytes.len() + 1);
            bytes.insert(at, (i / 11) as u8);
        }
        if i % 29 == 0 {
            bytes.clear()
        }
        let method = if i % 47 == 0 { "PUT" } else { "GET" };
        let url = if i % 43 == 0 { "/x" } else { "/" };
        let len = match i % 71 {
            0 => 0,
            1 => 2,
            _ => 1,
        };
        let issued = vec![(method.to_owned(), url.to_owned(), bytes.clone()); len];
        let r = matches_request("GET", "/", expected.as_ref(), &issued);
        let answer = k::ses_matches_request(
            b"GET",
            b"/",
            &want,
            len as u64,
            method.as_bytes(),
            url.as_bytes(),
            &bytes,
            &mut t,
            &mut data,
            &mut dst,
        )
        .unwrap();
        match r {
            Ok(b) => {
                assert_eq!(answer, i64::from(b), "match {i}: {v:?} {bytes:?}");
                pairs[b as usize] += 1;
            }
            Err(e) => {
                assert_eq!(
                    answer,
                    (2i64 << 32) + e.len() as i64,
                    "unsupported {i}: {v:?}"
                );
                assert_eq!(&dst[..e.len()], e.as_bytes(), "{i}: {v:?}");
                pairs[2] += 1;
            }
        }
        observed += 1;
    }
    println!(
        "{scalars} {observed} {} {} {} {} {} {}",
        counts[0], counts[1], counts[2], pairs[0], pairs[1], pairs[2]
    );
}

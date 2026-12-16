// Seeded native differential. The raw inputs go to Rust and K separately.
#![allow(dead_code, unused_imports)]
use contract_lower::LowerError;
use contract_syntax::{
    SourceLine,
    SourceWord::{Bare, Quoted},
};
mod pack;
mod reference;
mod k {
    include!("abi/sources.rs");
}
include!("private.rs");
include!("fetch_private.rs");

struct Seed(u64);
impl Seed {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as usize
    }
    fn pick<'a>(&mut self, values: &[&'a str]) -> &'a str {
        values[self.next() % values.len()]
    }
    fn compose(&mut self, first: &[&str], words: &[&str]) -> String {
        let mut s = self.pick(first).to_owned();
        for _ in 0..self.next() % 13 {
            s.push_str(self.pick(words));
        }
        s
    }
}
fn as_text(b: &[u8]) -> &str {
    std::str::from_utf8(b).unwrap()
}

fn json(s: &str, used: bool) {
    let len = s.len() + 64;
    let mut dst = vec![0; 6 * len];
    let mut tape = vec![0; len];
    let mut temp = vec![0; len];
    let mut lengths = [0; 2];
    let mut reference: serde_json::Value = serde_json::from_str(s).unwrap_or_default();
    assert_eq!(
        k::cl_sources_substitute(s.as_bytes(), &mut tape, &mut dst, &mut lengths).unwrap(),
        0,
        "{s:?}"
    );
    let mut at = 0;
    for (n, v) in lengths
        .into_iter()
        .zip([&reference["owner"], &reference["images"]["scheme"]])
    {
        let got = (n != u32::MAX).then(|| {
            let end = at + n as usize;
            let value = as_text(&dst[at..end]);
            at = end;
            value
        });
        assert_eq!(got, v.as_str(), "{s:?}");
    }
    let n =
        k::cl_mark_compiled_effects(s.as_bytes(), used, &mut tape, &mut temp, &mut dst).unwrap();
    assert_ne!(n, u32::MAX, "{s:?}");
    if used && reference["effect"] == true {
        reference["compiledEffect"] = true.into();
        assert_eq!(as_text(&dst[..n as usize]), reference.to_string(), "{s:?}");
    } else {
        assert_eq!(n, 0, "{s:?}");
    }
}

fn json_limits() {
    for depth in 125..=131 {
        json(
            &format!(
                r#"{{"effect":true,"x":{}0{}}}"#,
                "[".repeat(depth),
                "]".repeat(depth)
            ),
            true,
        );
    }
    for value in [
        "18446744073709551615",
        "18446744073709551616",
        "-9223372036854775808",
        "1e-5",
        "1e20",
        "-0.0",
        "1e400",
        "01",
        "1e+",
    ] {
        json(&format!(r#"{{"effect":true,"x":{value}}}"#), true);
    }
    json(
        &format!(r#"{{"owner":"{}","effect":true}}"#, "東京".repeat(8192)),
        true,
    );
    // Compare both public results first. Report best of three wall times
    // without imposing a machine-dependent time threshold on a shared host.
    for count in [1000, 2000, 4000, 8000, 16000] {
        for descending in [false, true] {
            use std::{fmt::Write, time::Instant};
            let mut s = String::from(r#"{"effect":true"#);
            for j in 0..count {
                let i = if descending { count - 1 - j } else { j };
                write!(&mut s, r#","k{i:05}":{i}"#).unwrap();
            }
            s.push('}');
            json(&s, true);
            let mut dst = vec![0; s.len() + 64];
            let mut tape = vec![0; dst.len()];
            let mut temp = vec![0; dst.len()];
            let mut lengths = [0; 2];
            let mut best = [u128::MAX; 3];
            for _ in 0..3 {
                let start = Instant::now();
                let mut reference: serde_json::Value = serde_json::from_str(&s).unwrap();
                reference["compiledEffect"] = true.into();
                let expected = reference.to_string();
                best[0] = best[0].min(start.elapsed().as_micros());
                let start = Instant::now();
                assert_eq!(
                    k::cl_sources_substitute(s.as_bytes(), &mut tape, &mut dst, &mut lengths)
                        .unwrap(),
                    0
                );
                best[1] = best[1].min(start.elapsed().as_micros());
                assert_eq!(lengths, [u32::MAX; 2]);
                let start = Instant::now();
                let n =
                    k::cl_mark_compiled_effects(s.as_bytes(), true, &mut tape, &mut temp, &mut dst)
                        .unwrap();
                best[2] = best[2].min(start.elapsed().as_micros());
                assert_eq!(&dst[..n as usize], expected.as_bytes());
            }
            println!(
                "json-us {count} {} {} {} {} {}",
                if descending { "desc" } else { "asc" },
                s.len(),
                best[0],
                best[1],
                best[2]
            );
        }
    }
}

fn request(d: &contract_syntax::SourceDecl) {
    let mut p = pack::Pack::default();
    p.lines(d);
    let mut row = [0; 32];
    let mut errors = [0; 128];
    let mut origin = [0; 1024];
    let mut dst = [0; 2048];
    let mut names = [0; 512];
    let n = k::cl_header_secrets(&p.data, &p.rows, &mut names).unwrap() as usize;
    let mut slots = names[..n].chunks_exact(3);
    for (name, span) in reference::header_secrets(d) {
        let item = slots.next().unwrap();
        assert_eq!(span, d.lines[item[0] as usize].span, "{d:?}");
        assert_eq!(
            name,
            as_text(&p.data[item[1] as usize..(item[1] + item[2]) as usize]),
            "{d:?}"
        );
    }
    assert!(slots.next().is_none(), "{d:?}");
    let count = k::cl_sources_check(
        &p.data,
        &p.rows,
        &[],
        false,
        &mut origin,
        &mut row,
        &mut errors,
    )
    .unwrap() as usize;
    match reference::check(d, &[]) {
        Err(issues) => {
            assert_eq!(count, issues.len(), "{d:?}");
            for (issue, e) in errors.chunks_exact(4).zip(issues) {
                let n = k::cl_sources_request_id(issue[0], &mut dst).unwrap() as usize;
                assert_eq!(as_text(&dst[..n]), e.id, "{d:?}");
                let n = k::cl_sources_request_message(
                    &p.data,
                    &p.rows,
                    &[],
                    d.name.as_bytes(),
                    &origin,
                    issue,
                    &mut dst,
                )
                .unwrap() as usize;
                assert_eq!(as_text(&dst[..n]), e.message, "{d:?}");
                assert_eq!(
                    d.lines.get(issue[1] as usize).map_or(d.span, |l| l.span),
                    e.span,
                    "{d:?}"
                );
            }
        }
        Ok(f) => {
            assert_eq!(count, 0, "{d:?}");
            let part = |i: usize| as_text(&p.data[row[i] as usize..(row[i] + row[i + 1]) as usize]);
            assert_eq!(part(2), f.url, "{d:?}");
            assert_eq!(as_text(&origin[..row[8] as usize]), f.origin, "{d:?}");
            assert_eq!(part(4), f.document, "{d:?}");
            assert_eq!(part(6), f.pointer, "{d:?}");
            assert_eq!(
                ["", "GET", "POST", "PUT", "PATCH", "DELETE"][row[0] as usize],
                f.method,
                "{d:?}"
            );
            assert_eq!(["", "json", "graphql"][row[1] as usize], f.body, "{d:?}");
            if let Some(pg) = f.paging {
                assert_eq!(row[10], u32::from(pg.max_pages), "{d:?}");
                if let Some((cursor, name)) = pg.body_cursor() {
                    assert_eq!(row[9], 2);
                    let at = row[11] as usize * 16;
                    let field = |i| {
                        as_text(
                            &p.data[p.rows[at + i] as usize
                                ..(p.rows[at + i] + p.rows[at + i + 1]) as usize],
                        )
                    };
                    assert_eq!((field(5), field(11)), (cursor, name), "{d:?}");
                } else {
                    assert_eq!(row[9], 1);
                }
            } else {
                assert_eq!(row[9], 0);
            }
            assert_eq!(row[15] as usize, f.headers.len(), "{d:?}");
            for (i, (name, value)) in f.headers.iter().enumerate() {
                let at = row[16 + i] as usize * 16;
                let word = |offset: usize| {
                    as_text(
                        &p.data[p.rows[at + offset] as usize
                            ..(p.rows[at + offset] + p.rows[at + offset + 1]) as usize],
                    )
                };
                assert_eq!((word(5), word(8)), (name.as_str(), value.as_str()), "{d:?}");
            }
            assert_eq!(
                (row[12] != u32::MAX).then(|| part(12)),
                f.secret.as_deref(),
                "{d:?}"
            );
        }
    }
}
// Index the K descriptors that actually arise from the Rust request cases.
// Replay on the three CLI arms checks every message, ID and location.
fn request_coverage() {
    fn bytes(hex: &str) -> Vec<u8> {
        hex.as_bytes()
            .chunks_exact(2)
            .map(|p| u8::from_str_radix(as_text(p), 16).unwrap())
            .collect()
    }
    fn words(hex: &str) -> Vec<u32> {
        bytes(hex)
            .chunks_exact(4)
            .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
            .collect()
    }
    let mut codes = std::collections::BTreeSet::new();
    let mut orders = std::collections::BTreeSet::new();
    for line in include_str!("vectors.log").lines() {
        let v: Vec<_> = line.split('\t').collect();
        if v[0] != "packet" || v[2] != "6" {
            continue;
        }
        let data = bytes(v[1]);
        let rows = words(v[3]);
        let args = words(v[4]);
        let (lines, params) = rows.split_at(args[0] as usize);
        let mut errors = vec![0; 4 * (8 + 2 * (lines.len() / 16))];
        let count = k::cl_sources_check(
            &data,
            lines,
            params,
            args[1] != 0,
            &mut vec![0; data.len() + 256],
            &mut vec![0; 16 + lines.len() / 16],
            &mut errors,
        )
        .unwrap();
        assert_eq!(count, words(v[5])[0], "{line}");
        let reasons: Vec<_> = errors
            .chunks_exact(4)
            .take(count as usize)
            .map(|e| e[0])
            .collect();
        codes.extend(reasons.iter().copied());
        if reasons.len() > 1 {
            orders.insert(reasons);
        }
    }
    assert_eq!(codes, (1..=38).collect());
    println!("request reasons {codes:?}");
    println!("request orders {orders:?}");
}

fn main() {
    request_coverage();
    json_limits();
    let sentinel = usize::try_from(u32::MAX).unwrap();
    assert_eq!(pack::try_count(sentinel - 1), Some(u32::MAX - 1));
    assert_eq!(pack::try_count(sentinel), None);
    assert_eq!(pack::try_count(sentinel + 1), None);
    // These frame sizes exceed the small Wasm harness stack. Use the
    // generated native entry and the pinned Rust conversion boundary.
    for argc in [65534u32, 65535, 65536, 65537] {
        let mut ops = vec![0; 20 + 2 * argc as usize];
        let count = k::cl_resource_args(b"x", b"", b"", b"", 0, argc, 0, &mut ops).unwrap();
        assert_eq!(count, argc + 2);
        let last = &ops[2 * (count as usize - 1)..];
        if let Ok(n) = u16::try_from(argc) {
            assert_eq!(&last[..2], &[10, n as u32]);
        } else {
            assert_eq!(last[0], 27);
        }
    }
    let mut rng = Seed(0xc0ffee_1162_0001);
    let mut d = contract_syntax::parse(include_str!("products.contract"))
        .unwrap()
        .sources
        .remove(0);
    // Exercise every percent-encoded byte pair, including incomplete
    // UTF-8 prefixes. Both readers receive the same URL and query name.
    let mut paging = d.clone();
    paging.lines.truncate(1);
    for (key, words) in [
        ("pointer", vec![Quoted("/items".into())]),
        (
            "next",
            vec![
                Bare("from".into()),
                Quoted("/cursor".into()),
                Bare("query".into()),
                Quoted("�".into()),
            ],
        ),
    ] {
        let mut span = d.span;
        span.line += crate::pack::count(paging.lines.len()) + 1;
        paging.lines.push(SourceLine {
            key: key.into(),
            span,
            words,
        });
    }
    for pair in 0..=u16::MAX {
        let [a, b] = pair.to_be_bytes();
        paging.lines[0].words[0] = Quoted(format!("https://example.com/?%{a:02X}%{b:02X}=1"));
        paging.lines[2].words[3] = Quoted(String::from_utf8_lossy(&[a, b]).into_owned());
        request(&paging);
    }
    println!("{} paging byte pairs", u32::from(u16::MAX) + 1);
    let mut words = [0; 1024];
    let mut bytes = [0; 2048];
    let mut count = 0usize;
    for byte in 0u8..=255 {
        let v = [b'/', byte];
        assert_eq!(
            k::cl_sources_pointer_ok(&v).unwrap(),
            std::str::from_utf8(&v).is_ok_and(pointer_ok)
        );
        if std::str::from_utf8(&v).is_err() {
            assert_eq!(k::cl_sources_expressions(&v, &mut words).unwrap() >> 32, 5);
            assert_eq!(k::cl_sources_grant(&v, true, &mut bytes).unwrap() >> 32, 6);
        }
    }
    for i in 0..1_000_000 {
        let p = rng.compose(
            &["", "/", "/a/", "~"],
            &[
                "/", "a", "~0", "~1", "~9", "~~", "~", "0", "1", "\0", "東", "\n",
            ],
        );
        assert_eq!(
            k::cl_sources_pointer_ok(p.as_bytes()).unwrap(),
            pointer_ok(&p),
            "{p:?}"
        );
        let mut line = rng.compose(
            &["", "{", "}", "{secret:", "{secret:a}", "{foo}"],
            &[
                "a",
                "中",
                "{",
                "}",
                "{secret:x}",
                "secret:",
                "{}",
                "\0",
                "\n",
                "\r",
                " ",
                "abc",
            ],
        );
        if i % 1024 < 3 {
            line = format!("{{secret:{}}}", "z".repeat(63 + i % 1024));
        }
        let result = k::cl_sources_expressions(line.as_bytes(), &mut words).unwrap();
        match expressions(&line) {
            Ok(items) => {
                assert_eq!(result, items.len() as u64 * 2, "{line:?}");
                for (pair, text) in words.chunks_exact(2).zip(items) {
                    assert_eq!(
                        &line[pair[0] as usize..(pair[0] + pair[1]) as usize],
                        text,
                        "{line:?}"
                    );
                }
            }
            Err(e) => assert_eq!(
                result >> 32,
                if e.starts_with("a `{`") { 1 } else { 2 },
                "{line:?}"
            ),
        }
        let url = rng.compose(
            &[
                "/",
                "//",
                "https://api.example/",
                "http://X:80",
                "https://[::1]/",
                "https://x:",
                "",
                "https://x/",
            ],
            &[
                "a", "?", "&", "{id}", "%ff", "\0", "\x7f", "\n", "@", "/", " ", "#", "東", "\\",
                "0", "65535", "65536",
            ],
        );
        let serving = rng.next() % 2 == 0;
        let got = k::cl_sources_grant(url.as_bytes(), serving, &mut bytes).unwrap();
        let (tag, text) = match grant(&url, serving) {
            Ok(v) => (0, v),
            Err(v) => (1, v),
        };
        assert_eq!(got >> 32, tag, "{url:?}");
        assert_eq!(
            as_text(&bytes[..(got & 0xffff_ffff) as usize]),
            text,
            "{url:?}"
        );
        let doc = rng.compose(
            &["query ", "{", "mutation ", "", "\u{feff}", "#"],
            &[
                "{",
                "}",
                "[",
                ")",
                "(",
                " ]",
                "query",
                "mutation",
                " subscription",
                "\n",
                "\r",
                "\\",
                "\"",
                "\\\"\"\"",
                "\"\"\"",
                "\0",
                " x1",
                "#",
            ],
        );
        assert_eq!(
            k::cl_sources_readonly(doc.as_bytes()).unwrap(),
            exact_plan::launch_set::is_readonly_graphql_document(&doc),
            "{doc:?}"
        );
        let mut s = String::from("{");
        for j in 0..rng.next() % 7 {
            if j > 0 {
                s.push(',');
            }
            s.push_str(rng.pick(&[
                r#""effect":true"#,
                r#""effect":false"#,
                r#""\u0065ffect":true"#,
                r#""owner":"\u6771""#,
                r#""owner":"""#,
                r#""owner":null"#,
                r#""owners":"x""#,
                r#""own\u0065rs":"x""#,
                r#""effects":true"#,
                r#""images":{"schemeAB":"x"}"#,
                r#""imagesX":{"scheme":"x"}"#,
                r#""owner":"\u+041""#,
                r#""images":{"scheme":"\u+000"}"#,
                r#""\u+06fwner":"x""#,
                r#""effect":true,"x":"\u+041""#,
                r#""\u+065ffect":true"#,
                r#""effect":true,"\u+061":1"#,
                r#""owner":"\uD800""#,
                r#""owner":"\u0000""#,
                r#""effect":true,"x":01"#,
                r#""effect":true,"x":1e+"#,
                r#""compiledEffect":false"#,
                r#""images":{"scheme":"a"}"#,
                r#""images":{"scheme":""}"#,
                r#""x":[1,{"u":"\n"}]"#,
                r#""longerThanEight":"東京""#,
                r#""owner":"\uD83C\uDF0E""#,
            ]));
        }
        s.push_str(rng.pick(&["}", "}", "}\r\n", "}", "", ",}", "}x"]));
        json(&s, rng.next() % 4 != 0);
        d.lines.truncate(1);
        d.lines[0].words[0] = Quoted(url);
        for (key, words) in [
            (
                "header",
                vec![
                    Bare(
                        rng.pick(&[
                            "X",
                            "X-Example",
                            "X-Build-/",
                            "X-Build-0",
                            "X-Build-8",
                            "X-Build-9",
                            "X-Build-:",
                            "Accept",
                            "Proxy-foo",
                            "a",
                            "sec-",
                            "bad key",
                            "",
                        ])
                        .into(),
                    ),
                    Quoted(line),
                ],
            ),
            ("pointer", vec![Quoted(p)]),
            (
                "method",
                vec![Quoted(
                    rng.pick(&["GET", "POST", "DELETE", "PATCH", "PUT", "TRACE", ""])
                        .into(),
                )],
            ),
            ("graphql", vec![Quoted(doc)]),
        ] {
            if key != "header" && rng.next() % 2 == 0 {
                continue;
            }
            let mut span = d.span;
            span.line += crate::pack::count(d.lines.len()) + 1;
            d.lines.push(SourceLine {
                key: key.into(),
                span,
                words,
            });
        }
        request(&d);
        count += 1;
    }
    println!("{count} generated cases per entry");
}

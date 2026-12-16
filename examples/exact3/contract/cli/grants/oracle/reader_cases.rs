//! Differential checks of all three Rust readers, including None vs Some([]).
mod reference;
mod examples {
    include!("harvest.rs");
}
#[cfg(sweep)]
#[path = "reader_link.rs"]
mod cli_k;
#[cfg(sweep)]
mod reader;
#[cfg(sweep)]
#[path = "abi/collect.rs"]
mod collect;
#[cfg(sweep)]
include!("collect_cases.rs");

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

fn keys_row(lits: &[reference::Lit], line: &str) {
    let source = lits.iter().map(|v| v.text.as_str()).collect::<String>();
    let mut at = 0;
    let mut spans = Vec::new();
    for v in lits {
        spans.extend([at, at + v.text.len(), v.joined as usize, v.grant as usize]);
        at += v.text.len();
    }
    let answers = reference::keys(lits, line).map_or_else(
        || "-".into(),
        |v| v.iter().map(|s| hex(s)).collect::<Vec<_>>().join(","),
    );
    let spans = spans
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",");
    println!("k\t{}\t{}\t{}\t{answers}", hex(&source), spans, hex(line));
}

fn escape_row(s: &str, ts: bool) {
    let ans = reference::decode_grant(s, ts).map_or_else(|| "-".into(), |a| hex(&a));
    println!("e\t{}\t{}\t{}", ts as u8, hex(s), ans);
}

fn example(s: &str, ts: bool) {
    let lits = reference::literals(s, ts);
    let shown = lits.as_ref().map_or_else(
        || "-".into(),
        |v| {
            v.iter()
                .map(|l| format!("{}:{}:{}", l.joined as u8, l.grant as u8, hex(&l.text)))
                .collect::<Vec<_>>()
                .join(",")
        },
    );
    println!("l\t{}\t{}\t{}", ts as u8, hex(s), shown);
    if let Some(v) = lits {
        keys_row(&v, "device.midi");
        for l in v {
            escape_row(&l.text, ts);
        }
    }
}

fn vectors() {
    examples::run();
    for ts in [false, true] {
        for s in [
            "",
            "🧭",
            "\\",
            "\\n\\r\\t",
            "\\'\\\"\\\\",
            "\\b\\f\\v",
            "\\00",
            "\\0d",
            "\\9",
            "\\😀",
            "\\\r\n \tfoo",
            "\\\r0",
            "\\\n\t \x0c\r\n\x0b",
            "\\\u{2028}x\\\u{2029}",
            "\\x0",
            "\\x",
            "\\xGG",
            "\\xff",
            "\\x80",
            "\\x7F",
            "\\u1234",
            "\\u{_}",
            "\\u{}",
            "\\u{1_0ffff}",
            "\\u{0000000}",
            "\\u{01234a}",
            "\\u{100000000}",
            "\\u{fffffffF}",
            "\\u{10ffff}",
            "\\u{d800}",
            "\\u{110000}",
            "\\u{0",
            "\\u{g}",
            "\\u",
            "\\u1",
            "\\z",
            "\\b",
            "\\v",
            "\\f",
            "\\1",
            "\\0",
            "\\x00",
            "\\u0000",
            "\\uDEAD",
            "\\u123g",
        ] {
            escape_row(s, ts);
        }
        for s in [
            "#",
            "#[x=\"",
            "/x\n/",
            "/x\u{2028}/",
            "",
            "'x'",
            "for(x) /['/]/",
            "while (x) /\"/g",
            "if(x) /'/",
            "with(x) /\"/",
            "return /\"/",
            "typeof /'/",
            "case /'/",
            "do /'/",
            "else /'/",
            "in /'/",
            "of /'/",
            "new /'/",
            "delete /'/",
            "void /'/",
            "throw /'/",
            "yield /'/",
            "await /'/",
            "a++ / b",
            "a-- / b",
            "a+ + /",
            "}/x/",
            "a = /[\\/]x/",
            "r#foo",
            "cr#x",
            "br\"x\"",
            "fr\"x\"",
            "format!(\"{}\", \"p\")",
            "concat!(format!(\"x\"), \"y\")",
            "concat!((\"x\"))\"y\"",
            "export/* x */ const grants:string='🕊';",
            "export const grants= \"a\" /*",
            "'\\",
            "#[foo[\"a\\\"b\"]]",
            "#![cfg(test)]",
            "fn grants(&self)->&str {\"id\"}",
            "'\\a12345678901'",
            "'\\a123456789012'",
            "'\\",
            "a / 3",
            "/*/",
            "/a\\",
            "/*!*/\"\"",
            "§x'∀' $a",
            "/*\r*/ \"x\" \r \"y\"",
            "export const grants=q",
            "export const grants",
            "export const grants: // x\rstring='ok';",
            "export const grants= // x\r'ok';",
            "export const grantsx=\"ok\"",
            "export const grants = `x${{ a: 'b' }.a}c${`z`}d`",
            "`abc\\",
            "`x${",
            "`",
            "'\n'",
            "export const grants: string = `pass`;",
            "export const grants='a'\n+",
            "export const grants='a'",
            "export const grants=\"a\";\nexport const grants=\"b\";",
        ] {
            example(s, ts);
        }
    }
    for kw in [
        "const",
        "let",
        "var",
        "function",
        "class",
        "export",
        "import",
        "interface",
        "type",
        "typeX",
        "a",
        "functionxx",
        "_",
        "$",
        "Ā",
        "",
    ] {
        example(&format!("export const grants='key'/*\r*/{kw} x"), true);
    }
    for line in ["device.midi", "auth.passkey", "abc", ""] {
        for joined in [false, true] {
            for s in [
                "",
                "device.midi -",
                "device.midi\t\tk",
                "device.midi k\n",
                "\\tdevice.midi k",
                "a\\tdevice.midi D.ä ",
                "device.midi .",
                "device.midi",
                "device.mid",
                "device.midi  k/",
                "auth.passkey a.b_c-d",
                "device.midi key\\",
                "device.midi  .k",
                "device.midi \u{2003}",
                "édevice.midi k",
                "\u{2003}device.midi éx",
                "xxx device.midi a device.midi b",
                "abc xyz",
                "  k",
            ] {
                keys_row(
                    &[reference::Lit {
                        text: s.into(),
                        joined,
                        grant: false,
                    }],
                    line,
                );
            }
        }
    }
}

#[cfg(sweep)]
static BYPASS: std::sync::OnceLock<String> = std::sync::OnceLock::new();
#[cfg(sweep)]
fn skip(name: &str) -> bool {
    BYPASS.get().is_some_and(|s| s == name)
}

#[cfg(sweep)]
fn controls(which: String) {
    BYPASS.set(which.clone()).unwrap();
    let example = "\"device.midi ok\"";
    let x = reader::literals(example, false);
    let list = [reader::Lit {
        text: "device.midi ok".into(),
        joined: false,
        grant: false,
    }];
    let wrong = if x.as_deref() != Some(&list) {
        "literals"
    } else if reader::keys(&list, "device.midi") != Some(vec!["ok".into()]) {
        "keys"
    } else if reader::decode_grant("a\\t", true).as_deref() != Some("a\t") {
        "decode_grant"
    } else {
        return;
    };
    println!("mismatch {wrong}");
    std::process::exit(7)
}

#[cfg(sweep)]
struct Rng(u32);
#[cfg(sweep)]
impl Rng {
    fn choose(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as usize) % n
    }
    fn pick<'a>(&mut self, values: &[&'a str]) -> &'a str {
        values[self.choose(values.len())]
    }
    fn text(&mut self, values: &[&str], max: usize) -> String {
        let n = self.choose(max) + 1;
        let mut s = String::new();
        for _ in 0..n {
            if self.choose(13) == 0 {
                s.push(char::from_u32(self.choose(0x110000) as u32).unwrap_or('λ'));
            } else {
                s.push_str(self.pick(values));
            }
        }
        s
    }
}

#[cfg(sweep)]
fn sweep() {
    const SEED: u32 = 0x9aa8ede7;
    let mut r = Rng(SEED);
    let (mut lex, mut escape, mut keys, mut malformed) = (0, 0, 0, 0);
    let mut cases = 0;
    let mut batch = Batch::default();
    for i in 0..1_000_000 {
        cases += 1;
        let ts = r.choose(2) == 1;
        let mut s = r.text(
            &[
                "/*",
                "*/",
                "//x",
                "a",
                "#[cfg(test)]",
                "#![cfg(test)]",
                "#[cfg(not(test))]",
                "#[cfg_attr(test,foo)]",
                "#[",
                "/* a /* */",
                "if",
                "else",
                "while",
                "throw",
                "with",
                "for",
                "return",
                "x++",
                "x-",
                "--",
                "/",
                "/x[\\/]y/",
                "/[/]",
                "r#",
                "cr",
                "br",
                "'\\a'",
                "'",
                "\"",
                "`",
                "${",
                "\\",
                "\\\"",
                "(",
                ")",
                "{",
                "}",
                "[",
                "]",
                " ",
                "\r",
                "\n",
                "\u{2028}",
                "\u{200e}",
                ";",
                "%",
                "a",
                "!",
                " + ",
                "export const grants=",
                "format!(",
                "concat!(",
                "fn grants(&self)->&str{",
                "fn grants()->&'static str{",
                "\"device.midi k\"",
                "device.",
                "设备",
                "`q${x}`",
                "'🪐'",
                "\0",
            ],
            17,
        );
        if i % 4 == 0 {
            let init = if ts {
                r.pick(&[
                    "export const grants = ",
                    "export /*c*/const grants: string=",
                    "export const grants=`",
                    "export const grants=\"",
                ])
            } else {
                r.pick(&[
                    "#[cfg(test)]\n",
                    "#![cfg_attr(feature=\"test\",ab)]\n",
                    "#[cfg(not(test))]\n",
                    "",
                    "#[cfg(test)] struct S;\n",
                ])
            };
            let extra = if ts {
                ""
            } else {
                "pub fn grants() -> &'static str { "
            };
            s = format!(
                "{init}{extra}\"device.midi x\"{}{}",
                if ts { "\nconst y=" } else { "}\n" },
                s
            );
        }
        let a = reference::literals(&s, ts);
        batch.append(i, s.as_bytes(), ts, a.as_deref());
        let b = reader::literals(&s, ts);
        assert_eq!(
            a.as_ref().map(|l| l.len()),
            b.as_ref().map(|l| l.len()),
            "{i} ts={ts} {s:?}"
        );
        if let Some(v) = a {
            for (x, y) in v.iter().zip(b.as_ref().unwrap()) {
                assert_eq!(
                    (&x.text, x.joined, x.grant),
                    (&y.text, y.joined, y.grant),
                    "{i} ts={ts} {s:?}"
                );
            }
        } else {
            lex += 1
        }
        let e = r.text(
            &[
                "\\",
                "\\r",
                "\\n",
                "\\b",
                "\\t",
                "\\f",
                "\\v",
                "\\0",
                "\\9",
                "\\\r\n",
                "\\\u{2028}",
                "\\\n",
                "\\x",
                "\\x7f",
                "\\xFF",
                "\\u",
                "\\u{",
                "\\u{0_01}",
                "\\u{110000}",
                "\\u{1f60e}",
                "\\uD820",
                "\\u0123",
                "\\u{FFFFFFFF}",
                "\\u{100000000}",
                "\\a",
                "\\é",
                "\\'",
                "\\\"",
                "\\\\",
                "😀",
                "z",
                "0",
                "_",
                "}",
                " ",
                "α",
                "\0",
            ],
            9,
        );
        let expected = reference::decode_grant(&e, ts);
        if expected.is_none() {
            escape += 1
        }
        assert_eq!(expected, reader::decode_grant(&e, ts), "{i} ts={ts} {e:?}");
        let line = r.pick(&[
            "device.midi",
            "device.camera",
            "auth.passkey",
            "",
            ".",
            "midi",
            "α.β",
            "device.",
        ]);
        let mut ra = Vec::new();
        let mut rb = Vec::new();
        for _ in 0..=r.choose(3) {
            let mut text = r.text(
                &[
                    "device.",
                    "device.midi",
                    "device.midi x",
                    "\\n",
                    "\\t",
                    " ",
                    "\t",
                    "  ",
                    ".x",
                    "a.b",
                    "-",
                    "_",
                    "9",
                    "β",
                    "α.β",
                    "auth.passkey",
                    "device.camera ",
                    "\u{2003}",
                    "/",
                    "\\",
                    "😀",
                    "",
                    line,
                ],
                10,
            );
            if r.choose(3) == 0 {
                text = format!("{line} {text}")
            }
            let joined = r.choose(2) == 0;
            ra.push(reference::Lit {
                text: text.clone(),
                joined,
                grant: false,
            });
            rb.push(reader::Lit {
                text,
                joined,
                grant: false,
            });
        }
        let expected = reference::keys(&ra, line);
        if expected.is_none() {
            keys += 1
        }
        assert_eq!(expected, reader::keys(&rb, line), "{i} {line:?} {ra:?}");
        if i % 10 == 0 {
            let mut bytes = s.into_bytes();
            bytes.push(255);
            let n = bytes.len();
            assert!(std::str::from_utf8(&bytes).is_err());
            assert_eq!(
                cli_k::cli_literals(
                    &bytes,
                    ts,
                    &mut [],
                    &mut [],
                    &mut [],
                    &mut [],
                    &mut [],
                    &mut []
                )
                .unwrap(),
                -3
            );
            assert_eq!(
                cli_k::cli_decode_grant(&bytes, ts, &mut vec![0; n]).unwrap(),
                -2
            );
            assert_eq!(
                cli_k::cli_grant_keys(
                    &bytes,
                    &[0, n as u32, 0, 0],
                    line.as_bytes(),
                    &mut vec![0; n * 2]
                )
                .unwrap(),
                -3
            );
            batch.append(i, &bytes, ts, None);
            malformed += 1;
        }
    }
    println!("seed {SEED:08x} cases {cases} unknown {lex} {escape} {keys} invalid {malformed}");
}

fn main() {
    #[cfg(not(sweep))]
    vectors();
    #[cfg(sweep)]
    match std::env::args().nth(1) {
        None => sweep(),
        Some(s) => controls(s),
    }
}

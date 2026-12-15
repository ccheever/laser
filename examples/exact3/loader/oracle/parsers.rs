// Seeded native differential. The private Rust routines are extracted verbatim
// from the same tree as the Cargo library. Only the return projection is local.
use exact_loader::exls::{self, ExlsManifest, ExlsRow};
mod k {
    include!(concat!(env!("TMPDIR"), "/loader.rs"));
}
#[allow(dead_code)]
mod wire {
    use exact_loader::exls::{ExlsManifest, ExlsRow, EXLS_MAX_BYTES};
    include!(concat!(env!("TMPDIR"), "/wire.inc"));
}
mod reference {
    use exact_loader::Time;
    include!(concat!(env!("TMPDIR"), "/private.inc"));
    pub fn url(base: &str, link: &str) -> Option<String> {
        let b = ParsedUrl::parse(base)?;
        let a = resolve_uri_reference(&b, link.trim())?;
        (a.normalized_origin() == b.normalized_origin()).then(|| a.normalized_url())
    }
    pub fn headers(
        h: &[(String, String)],
    ) -> (
        u64,
        Option<u64>,
        u64,
        u64,
        usize,
        Option<String>,
        Option<String>,
    ) {
        let d = parse_directives(h);
        let flags = u64::from(d.no_store)
            + 2 * u64::from(d.no_cache)
            + 4 * u64::from(d.must_revalidate)
            + 8 * u64::from(d.vary_star);
        (
            flags,
            d.max_age_ms,
            d.swr_ms,
            parse_age_ms(h),
            entry_bytes(&[], h),
            first_header(h, "etag"),
            first_header(h, "last-modified"),
        )
    }
}
const SEED: u64 = 0x1240_0012_4773_1101;
struct Gen(u64);
impl Gen {
    fn pick(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as usize) % n
    }
    fn word<'a>(&mut self, words: &[&'a str]) -> &'a str {
        words[self.pick(words.len())]
    }
    fn text(&mut self, n: usize) -> String {
        let mut s = String::new();
        for _ in 0..self.pick(n + 1) {
            s.push_str(self.word(&[
                "0", "1", "9", "x", "A", "/", "?", "#", "..", "%2f", "é", "🦀", "\u{301}",
                "\u{200d}", "\t", "\r", "\n", " ", "\\", ":", "[", "]", "@", "\0", "\u{7f}",
                "\u{3000}", "\"", "|", "=", "-",
            ]));
        }
        s
    }
    fn absolute(&mut self) -> String {
        let scheme = self.word(&["http", "https", "HTTP", "htTps", "ftp", "http", "https", ""]);
        let host = self.word(&[
            "localhost",
            "LOCALHOST.",
            "localhost.evil",
            "127.0.0.1",
            "[::1]",
            "[::1",
            "x",
            "user@x",
            "é",
            "[a]",
            "",
            ":",
            "a.test",
        ]);
        let port = self.word(&[
            "", ":", ":80", ":443", ":65535", ":65536", ":0000000", ":-1", "", ":1:2", "",
        ]);
        let sep = self.word(&["/", "/a/../", "//", "?q=", "#", "/x//b/", "/./", ""]);
        format!("{scheme}://{host}{port}{sep}{}", self.text(7))
    }
    fn fields(&mut self, n: usize) -> Vec<(String, String)> {
        let mut h = Vec::new();
        for _ in 0..n {
            let name = self.word(&[
                "Age",
                "AGE",
                "Cache-Control",
                "cache-control",
                "Cache-Control",
                "Vary",
                "ETag",
                "Last-Modified",
                "ETAG",
                "vary",
                "X",
                "x",
                "Host",
                "sec-",
                "",
                "invalid name",
            ]);
            let mut value = String::new();
            for j in 0..=self.pick(if name.eq_ignore_ascii_case("cache-control") {
                5
            } else {
                2
            }) {
                if j != 0 {
                    value.push(',')
                }
                value.push_str(self.word(&["", " ", "\t", "\u{2003}", ""]));
                if name.eq_ignore_ascii_case("cache-control") {
                    value.push_str(self.word(&[
                        "no-store",
                        "no-cache",
                        "must-revalidate",
                        "MAX-age",
                        "max-age",
                        "stale-while-revalidate",
                        "max-age",
                        "other",
                        "",
                    ]));
                    if self.pick(4) == 0 {
                        continue;
                    }
                    value.push_str(self.word(&["=", " = ", "=\t", "=="]));
                }
                if self.pick(5) == 0 {
                    value.push_str(&self.text(10))
                } else {
                    value.push_str(self.word(&[
                        "",
                        "0",
                        "1",
                        "*",
                        "12",
                        "003",
                        "\"42\"",
                        "\" 9 \"",
                        "-1",
                        "18446744073709551",
                        "18446744073709552",
                        "18446744073709551615",
                        "18446744073709551616",
                        "1x",
                        "\u{a0}5\n",
                        "W/\"x\"",
                    ]))
                }
            }
            h.push((name.into(), value));
        }
        h
    }
}
fn check_headers(h: &[(String, String)]) {
    let (mut text, mut spans) = (vec![], vec![]);
    for (a, b) in h {
        for s in [a, b] {
            spans.push(u32::try_from(text.len()).unwrap());
            text.extend(s.as_bytes());
            spans.push(u32::try_from(text.len()).unwrap());
        }
    }
    let mut d = [0; 9];
    assert_eq!(
        k::loader_headers(&text, &spans, &mut d),
        Ok(true),
        "headers {h:?}"
    );
    let val = |p: usize| {
        (d[p + 1] != 0)
            .then(|| String::from_utf8(text[d[p] as usize..d[p + 1] as usize].to_vec()).unwrap())
    };
    assert_eq!(
        (
            d[0] & 15,
            (d[0] & 16 != 0).then_some(d[1]),
            d[2],
            d[3],
            d[4] as usize,
            val(5),
            val(7)
        ),
        reference::headers(h),
        "headers {h:?}"
    );
    let mut out = vec![0; text.len() * 6 + 12 * h.len() + 2];
    let n = k::loader_debug_headers(&text, &spans, &mut out).unwrap();
    assert_eq!(
        &out[..n as usize],
        format!("{h:?}").as_bytes(),
        "header debug {h:?}"
    );
}
fn main() {
    let mut scalars = 0u32;
    let mut out = [0; 20];
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let mut b = [0; 4];
        let s: &str = c.encode_utf8(&mut b);
        let n = k::loader_debug(s.as_bytes(), 0, &mut out).unwrap();
        assert_eq!(&out[..n as usize], format!("{s:?}").as_bytes(), "{c:?}");
        scalars += 1;
    }
    let mut rng = Gen(SEED);
    let mut counts = [0usize; 5];
    let mut accepted = [0usize; 5];
    let mut dst = vec![0; 512];
    let prefix = exls::sha256_prefix_8(b"binding");
    let row = ExlsRow {
        method: "GET".into(),
        url: "https://a.test".into(),
        headers: vec![("X".into(), "a".into())],
        body: vec![],
    };
    for i in 0..1_000_000usize {
        let mut url = rng.absolute();
        if i % 7 == 0 {
            url = format!("http://localhost/{}", rng.text(15))
        }
        if i % 8192 == 0 {
            url = "https://a.test/".to_owned() + &"x".repeat(65535);
        }
        let clear = rng.pick(2) == 0;
        let allow = reference::is_allowed_url(&url, clear);
        assert_eq!(
            k::loader_allowed_url(url.as_bytes(), clear),
            Ok(allow),
            "admission {i} {url:?} {clear}"
        );
        counts[0] += 1;
        accepted[0] += usize::from(allow);
        let base = if i % 3 == 0 {
            rng.absolute()
        } else {
            format!("https://a.test/x/y/{}?z", rng.text(5))
        };
        let link = match rng.pick(5) {
            0 => url.clone(),
            1 => format!("//a.test/{}", rng.text(7)),
            2 => format!("../x/{}", rng.text(8)),
            3 => rng
                .word(&["", "?", "#", "/../", "..", "//", "./", "\u{a0}?a\t"])
                .into(),
            _ => rng.text(14),
        };
        dst.resize(base.len() + link.len() + 16, 0);
        let n = k::loader_url(base.as_bytes(), link.as_bytes(), &mut dst)
            .unwrap_or_else(|e| panic!("resolution {i} {base:?} {link:?} {e:?}"));
        let actual = (n != 0).then(|| std::str::from_utf8(&dst[..n as usize]).unwrap());
        assert_eq!(
            actual,
            reference::url(&base, &link).as_deref(),
            "resolution {i} {base:?} {link:?}"
        );
        counts[1] += 1;
        accepted[1] += usize::from(actual.is_some());
        let n = rng.pick(9);
        let mut h = rng.fields(n);
        if i % 8192 == 0 {
            h.push((
                "Cache-Control".into(),
                "max-age=".to_owned() + &"0".repeat(65535) + "5",
            ))
        }
        check_headers(&h);
        counts[2] += 1;
        accepted[2] += 1;
        let mut sample = row.clone();
        let kind = rng.pick(10);
        if kind == 0 {
            sample.method = rng.text(7)
        }
        if kind == 1 {
            sample.url = url
        }
        if kind == 2 {
            sample.headers = h
        }
        if kind >= 3 {
            sample.headers[0].1 = rng.text(12).replace(['\n', '\r', '\0'], "!")
        }
        if kind == 4 {
            sample.method = "POST".into()
        }
        sample.body = (0..rng.pick(12))
            .map(|_| u8::try_from(rng.pick(256)).unwrap())
            .collect();
        let mut count = if i % 31 == 0 { rng.pick(10) } else { 1 };
        match i % 8192 {
            0..=2 => {
                sample = row.clone();
                sample.body.resize(21813 + usize::from(i % 8192 == 2), 0);
                count = 3;
            }
            3 | 4 => {
                sample = row.clone();
                sample.body.resize(32768 + i % 8192 - 3, 255);
                count = 1;
            }
            5 | 6 => {
                sample = row.clone();
                sample.headers = vec![("A".into(), "x".into()); 16 + i % 8192 - 5];
                count = 8;
            }
            7 | 8 => {
                sample = row.clone();
                sample.headers[0].1 = "x".repeat(65535 + i % 8192 - 7);
                count = 1;
            }
            _ => {}
        }
        let mut manifest = ExlsManifest {
            flags: u16::try_from(rng.pick(4)).unwrap(),
            plan_sha256_prefix: prefix,
            pre_url_rows: vec![sample; count],
        };
        if i % 8192 == 1 {
            manifest.pre_url_rows[0].body.push(0);
            manifest.pre_url_rows[1].body.push(0);
        }
        let encoded = exls::encode(&manifest);
        assert_eq!(wire::encode(&manifest), encoded, "encode {i} {manifest:?}");
        counts[3] += 1;
        accepted[3] += usize::from(encoded.is_ok());
        let mut bytes =
            encoded.unwrap_or_else(|_| [b"EXLS\x01\0\0\0".as_slice(), &prefix, &[1]].concat());
        let len = bytes.len();
        match i % 11 {
            0 => bytes.truncate(rng.pick(len + 1)),
            1 => bytes.push(u8::try_from(i % 256).unwrap()),
            2 | 3 => {
                let pos = rng.pick(len);
                bytes[pos] = u8::try_from(i % 256).unwrap()
            }
            4 => bytes[16] = u8::try_from(i % 256).unwrap(),
            5 => {
                bytes.resize(20, 0);
                bytes[17..20].copy_from_slice(&[1, 0, u8::try_from(i % 256).unwrap()]);
            }
            6 => {
                let pos = rng.pick(len);
                bytes[pos] ^= 255;
            }
            7 => {
                bytes = (0..rng.pick(60))
                    .map(|_| u8::try_from(rng.pick(256)).unwrap())
                    .collect()
            }
            _ => {}
        }
        if i % 16384 == 0 {
            bytes.resize(65537, 0)
        }
        let expected = match rng.pick(3) {
            0 => Some(&b"binding"[..]),
            1 => Some(&b"wrong"[..]),
            _ => None,
        };
        let decoded = exls::decode(&bytes, expected, clear);
        assert_eq!(
            wire::decode(&bytes, expected, clear),
            decoded,
            "decode {i} {bytes:?} {expected:?} {clear}"
        );
        counts[4] += 1;
        accepted[4] += usize::from(decoded.is_ok());
    }
    println!("{{\"seed\":{SEED},\"unicode_scalars\":{scalars},\"entries\":[\"is_allowed_url\",\"resolve_uri_reference\",\"headers\",\"encode\",\"decode\"],\"cases\":{counts:?},\"accepted\":{accepted:?}}}");
}

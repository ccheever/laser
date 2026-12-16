// Inputs are Rust str. Arbitrary invalid byte sequences belong to the blob and plan suites.
fn step(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn choose<'a>(seed: &mut u32, parts: &[&'a str]) -> &'a str {
    parts[(step(seed) >> 8) as usize % parts.len()]
}
fn tag_case(i: u32, seed: &mut u32) -> String {
    let lang = choose(
        seed,
        &[
            "en", "fr", "ar", "zh", "de", "lt", "es", "sv", "hi", "und", "az", "ja", "pt", "ko",
            "ru", "tr", "hi", "zh", "en", "en",
        ],
    );
    let script = choose(
        seed,
        &["", "-Latn", "-Hant", "-Hans", "-Cyrl", "-Arab", "-Adlm", ""],
    );
    let region = choose(
        seed,
        &[
            "", "-GB", "-TW", "-CA", "-US", "-001", "-419", "-CN", "-HK", "-JP", "",
        ],
    );
    let ext = choose(
        seed,
        &[
            "",
            "-u-ca-gregory",
            "-u-kn",
            "-u-kf-upper",
            "-u-kn-false",
            "-u-co-phonebk",
            "-x-ignored",
            "-a-abcdefgi",
            "-u-sd-usca",
            "-t-fr-latn-US-k0-abc",
            "-u-ca-buddhist-nu-latn",
            "-u-kn-true-kn-false",
        ],
    );
    match i % 16 {
        0 => format!("{lang}{script}{region}{ext}"),
        1 => format!("{lang}{region}-{:08x}{ext}", step(seed)),
        2 => format!(
            "{lang}-u-{}-{}-{}",
            choose(seed, &["ca", "nu", "kn", "sd", "kf", "co", "tz"]),
            choose(
                seed,
                &["foo", "true", "abcdefgi", "USCA", "zz", "h12", "1234"]
            ),
            choose(seed, &["ca", "true", "kf", "abc"])
        ),
        3 => format!("{lang}{region}-x-{:08x}", step(seed)),
        4 => format!(
            "{lang}{script}-{}",
            choose(
                seed,
                &[
                    "",
                    "_",
                    "!",
                    "é",
                    "a!",
                    "abcdefghj",
                    "ä",
                    "\n",
                    "X",
                    "x-",
                    "a-a",
                    "01-",
                    "123abc789",
                    "1234-1234"
                ]
            )
        ),
        5 => format!("{lang}{region}{ext}-x-{:08x}", step(seed)),
        6 => format!(
            "{lang}{region}-u-{}",
            choose(
                seed,
                &[
                    "",
                    "!",
                    "!x",
                    "12",
                    "a1",
                    "a",
                    "b00",
                    "ca-",
                    "ca-a-xx",
                    "ca-u-ca",
                    "nu-1",
                    "kn-false-kn-true",
                    "nu-abc-abc"
                ]
            )
        ),
        7 => format!(
            "{lang}-t-{}",
            choose(
                seed,
                &[
                    "",
                    "en-GB",
                    "fr-a0",
                    "a0-abc",
                    "en-a0-x",
                    "zh-1234-1234",
                    "zh-1234-1234-u",
                    "en-Latn-419",
                    "a0-xx",
                    "zh-Hant-a0-abc"
                ]
            )
        ),
        8 => format!(
            "{lang}-{:08x}-{}",
            step(seed),
            char::from_u32((i / 16) % 32).unwrap()
        ),
        9 => format!(
            "{}{region}{ext}",
            choose(
                seed,
                &[
                    "", "aa", "a", "abcd", "1", "fu!", "en_US", "EN", "é", "zz", "zxx", "und",
                    "abcdefgh"
                ]
            )
        ),
        10 => format!(
            "{lang}{region}-u-ca-{}-x-{:08x}",
            choose(
                seed,
                &["gregory", "japanese", "buddhist", "roc", "islamic", "chinese"]
            ),
            step(seed)
        ),
        11 => format!(
            "{lang}-{}-{}{}",
            choose(seed, &["1901", "ABCDE", "a1b2c3d4"]),
            choose(seed, &["1901", "abcde", "1996"]),
            ext
        ),
        12 => format!(
            "{lang}{script}{region}-a-abc-b-{}",
            choose(
                seed,
                &[
                    "",
                    "12345678",
                    "a",
                    "abcdefghi",
                    "é",
                    "ok-a-repeat",
                    "ok-x-any"
                ]
            )
        ),
        13 => format!(
            "{lang}-u-{}-{}-x-{:08x}",
            choose(seed, &["kn", "ka", "zz", "ca"]),
            choose(seed, &["abc", "foo", "true", "bar", "abcdefgh"]),
            step(seed)
        ),
        14 => format!(
            "{lang}{region}-x-{}",
            "A".repeat((step(seed) % 10) as usize)
        ),
        _ => format!("{lang}{region}{ext}"),
    }
}

// Mix valid and malformed extension parts at byte boundaries. Keep the
// original generator and its seed independent of this extra million.
fn extension_case(seed: &mut u32) -> String {
    let mut tag = choose(
        seed,
        &[
            "en", "co", "vG", "JJK", "fr-CA", "zh-Hant", "sr-Latn", "en-1901",
        ],
    )
    .to_owned();
    for _ in 0..=step(seed) % 3 {
        tag.push('-');
        tag.push_str(choose(
            seed,
            &["a", "B", "j", "s", "0", "9", "x", "T", "u", "k", "a", "b"],
        ));
        for _ in 0..=step(seed) % 5 {
            tag.push('-');
            tag.push_str(choose(
                seed,
                &[
                    "ab",
                    "true",
                    "kf",
                    "kn",
                    "k0",
                    "us",
                    "abc",
                    "Z3l9RaXi",
                    "st_ECY0",
                    "_",
                    "__",
                    "İ",
                    "ı",
                    "é",
                    "K",
                    "a\0",
                    "a b",
                    "a-b",
                    "a1234567",
                    "a12345678",
                    "İ234567",
                    "İ2345678",
                    "",
                    "0",
                    "-",
                    "e69",
                ],
            ));
        }
    }
    tag
}

// Compose BCP 47 productions independently of the two older corpora. ICU
// implements a subset. Its actual answer, including error text, is the oracle.
const SINGLETONS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
const BCP_CASES: u32 = 1_000_000;
struct Grammar(u64);
impl Grammar {
    fn pick(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn word(&mut self, alphabet: &[u8], lo: usize, hi: usize) -> String {
        let n = lo + self.pick(hi + 1 - lo);
        (0..n)
            .map(|_| alphabet[self.pick(alphabet.len())] as char)
            .collect()
    }
    fn case(&mut self, i: u32) -> String {
        let letters = &SINGLETONS[10..];
        let digits = &SINGLETONS[..10];
        // Exercise the entire ordered product, including duplicates. A
        // singleton after x is a private-use subtag, even when it is x.
        let pair = (i as usize) < SINGLETONS.len().pow(2);
        let mut parts = vec![if pair {
            "en".into()
        } else {
            match self.pick(10) {
                0..=3 => self.word(letters, 2, 3),
                4 => self.word(letters, 4, 8),
                _ => ["es", "en", "zh", "fr", "und"][self.pick(5)].into(),
            }
        }];
        if !pair {
            if self.pick(16) == 0 {
                for _ in 0..=self.pick(3) {
                    parts.push(self.word(letters, 3, 3));
                }
            }
            if self.pick(3) == 0 {
                parts.push(self.word(letters, 4, 4));
            }
            match self.pick(4) {
                0 => parts.push(self.word(letters, 2, 2)),
                1 => parts.push(self.word(digits, 3, 3)),
                _ => (),
            }
            for _ in 0..self.pick(3) {
                let v = if self.pick(2) == 0 {
                    self.word(SINGLETONS, 5, 8)
                } else {
                    self.word(digits, 1, 1) + &self.word(SINGLETONS, 3, 3)
                };
                parts.push(v.clone());
                if self.pick(32) == 0 {
                    parts.push(v);
                }
            }
        }
        let count = if pair { 2 } else { self.pick(7) };
        for j in 0..count {
            let singleton = if pair {
                SINGLETONS[if j == 0 {
                    i as usize / 36
                } else {
                    i as usize % 36
                }]
            } else {
                SINGLETONS[self.pick(SINGLETONS.len())]
            };
            parts.push((singleton as char).to_string());
            match singleton {
                b'u' => {
                    let keyword = [
                        "kn",
                        "ca-gregory",
                        "kf-upper",
                        "attr-nu-latn",
                        "co-phonebk",
                        "kn-true-kn-false",
                        "sd-usca",
                        "0a-123",
                    ][self.pick(8)];
                    parts.extend(keyword.split('-').map(str::to_owned));
                }
                b't' => {
                    let transform = [
                        "en",
                        "de-latn-de",
                        "en-1901-m0-abc",
                        "h0-hybrid",
                        "a0-abc-b1-xyz",
                    ][self.pick(5)];
                    parts.extend(transform.split('-').map(str::to_owned));
                }
                _ => {
                    for _ in 0..=self.pick(3) {
                        parts.push(self.word(SINGLETONS, if singleton == b'x' { 1 } else { 2 }, 8));
                    }
                }
            }
        }
        if !pair {
            if self.pick(7) == 0 {
                parts.push("x".into());
                parts.push(self.word(SINGLETONS, 1, 8));
            }
            let at = self.pick(parts.len());
            match self.pick(24) {
                0..=4 => {
                    let invalid = [
                        "", "_", "\0", "İ", "ı", "é", "K", "ß", "😀", " ", "Ａ", "١", "#", "\x7f",
                    ];
                    parts[at] = self.word(SINGLETONS, 0, 9) + invalid[self.pick(invalid.len())];
                }
                5 => parts[at] = self.word(SINGLETONS, 0, 10),
                6 => parts.push(String::new()),
                7 => parts.insert(0, String::new()),
                8 => parts.truncate(at),
                9 => parts.insert(at, parts[at].clone()),
                10 => parts.push(self.word(SINGLETONS, 1, 1)),
                11 => return parts.join("_"),
                12 => parts = vec!["x".into(), self.word(SINGLETONS, 1, 8)],
                13 => {
                    return ["i-klingon", "en-GB-oed", "zh-min-nan", "sgn-BE-FR"][self.pick(4)]
                        .into()
                }
                _ => (),
            }
        }
        for word in &mut parts {
            if self.pick(2) == 0 {
                word.make_ascii_uppercase();
            }
        }
        parts.join("-")
    }
}

// Concentrate on the junctions between variants and extensions. Repeat sd
// before and after rg or dl, and damage individual parts independently.
const KEY_CASES: u32 = 1_000_000;
fn key_case(seed: &mut u32) -> String {
    let lang = choose(
        seed,
        &["en", "en-US", "es", "de", "fr-CA", "zh", "und", "abc"],
    );
    let variant = choose(
        seed,
        &[
            "",
            "-0abc",
            "-0abc-0abc",
            "-9zz9",
            "-1901",
            "-0ab",
            "-12345",
        ],
    );
    let value = |s: &mut u32| {
        choose(
            s,
            &[
                "ustx",
                "true",
                "true-gbsct",
                "gbsct-true",
                "usca",
                "001a",
                "001",
                "001abcd",
                "caabc",
                "us",
                "us12345",
                "ustx-usca",
                "us1",
                "abc",
                "USNY",
                "u1x",
                "foo-true",
            ],
        )
    };
    let first = value(seed);
    let next = value(seed);
    let middle = choose(
        seed,
        &[
            "",
            "-rg-uszzzz",
            "-dl-true",
            "-rg-true-dl-aabb",
            "-kn-true",
            "-ca",
        ],
    );
    let key = choose(seed, &["sd", "sd", "sd", "dl", "rg"]);
    let unicode = format!("u-{key}-{first}{middle}-sd-{next}");
    let other = choose(
        seed,
        &[
            "3-ab-s-h4",
            "5-abc",
            "x-us",
            "0-xz",
            "z-x1",
            "t-en-h0-abc",
            "t-a0-k0-val",
            "t-de-0abc-k0-true",
            "a-12-b-567",
            "x-1-x-abc",
        ],
    );
    let mut tag = if step(seed) >> 31 == 0 {
        format!("{lang}{variant}-{unicode}-{other}")
    } else {
        format!("{lang}{variant}-{other}-{unicode}")
    };
    let index = (step(seed) as usize >> 8) % tag.len();
    match (step(seed) >> 12) % 9 {
        0 => tag = tag.replace('-', "_"),
        1..=3 => tag.insert_str(
            index,
            choose(seed, &["İ", "ı", "é", "K", "K", "\0", " ", "-", "--"]),
        ),
        4 => tag.truncate(index),
        5 => tag.make_ascii_uppercase(),
        _ => (),
    }
    tag
}

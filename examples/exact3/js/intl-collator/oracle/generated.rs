extern crate exact_js_intl_pack;
use exact_js_intl_collator::*;
include!("locale_cases.inc");
mod port {
    mod k {
        include!(env!("K_ABI"));
    }
    include!("collator.inc");
}
fn var(data: &mut Vec<u8>, mut x: u64) {
    while x > 127 {
        data.push((x as u8) | 128);
        x >>= 7;
    }
    data.push(x as u8);
}
fn field(data: &mut Vec<u8>, b: &[u8]) {
    var(data, b.len() as u64);
    data.extend(b);
}
fn wire(i: u32, seed: &mut u32, data: &mut Vec<u8>) {
    data.clear();
    data.extend(b"EXICU02\0");
    let payloads = (step(seed) >> 16) % 4;
    var(data, payloads.into());
    for _ in 0..payloads {
        let n = [0, 1, 2, 4, 127, 128][step(seed) as usize % 6];
        var(data, n);
        for _ in 0..n {
            data.push((step(seed) >> 16) as u8)
        }
    }
    let markers = 1 + (step(seed) >> 16) % 3;
    var(data, markers.into());
    for j in 0..markers {
        data.extend(step(seed).to_le_bytes());
        let checksum = if j == 0 && i % 10 == 0 {
            (i / 10) as u8
        } else {
            (step(seed) >> 13) as u8 & 1
        };
        data.push(checksum);
        if checksum == 1 {
            var(
                data,
                if i % 3 == 0 {
                    u64::MAX
                } else {
                    u64::from(step(seed))
                },
            );
        }
        data.push(if j == 0 && i % 10 == 1 {
            (i / 10) as u8
        } else {
            (step(seed) >> 22) as u8 & 1
        });
        let n = (step(seed) >> 12) % 4;
        var(data, n.into());
        for _ in 0..n {
            field(
                data,
                choose(seed, &["en", "ja", "und", "", "zh-Hant", "a\0\n", "💻"]).as_bytes(),
            );
            if i % 10 == 2 {
                field(data, &[0xf5, (i >> 8) as u8]);
            } else {
                field(
                    data,
                    choose(seed, &["", "emoji", "kn", "a\r\nb"]).as_bytes(),
                )
            }
            var(
                data,
                if i % 10 == 3 {
                    u64::from(u32::MAX) + 1
                } else {
                    u64::from(step(seed))
                },
            );
        }
    }
    let at = step(seed) as usize % data.len();
    match i % 10 {
        4 => data.truncate(at),
        5 => data[at] ^= 0xff,
        6 => {
            data.truncate(8);
            data.extend([255; 10]);
        }
        7 => data.extend([0, 127]),
        _ => (),
    }
}
fn main() {
    let mut seed = 0xfa6a2bc;
    let mut data = Vec::new();
    let mut accepted = 0;
    let mut wires = 0;
    for i in 0..1_000_000 {
        wire(i, &mut seed, &mut data);
        let x =
            CollatorCatalogue::from_postcard(&data).map(|v| (v.cache_len(), v.formatter_builds()));
        let y = port::CollatorCatalogue::from_postcard(&data)
            .map(|v| (v.cache_len(), v.formatter_builds()));
        assert_eq!(x, y, "wire {i} {data:?}");
        if x.is_ok() {
            accepted += 1
        }
        wires += 1;
    }
    println!("from_postcard {wires} {accepted}");
    let blob = std::fs::read("all.blob").unwrap();
    let mut r = CollatorCatalogue::from_postcard(&blob).unwrap();
    let mut k = port::CollatorCatalogue::from_postcard(&blob).unwrap();
    let mut valid = 0;
    let mut calls = 0;
    let accents = [
        "", "á", "ä", "a\u{308}", "ą", "ç", "cH", "ø", "\0", "\n", "ß", "😀", "ガ", "が", "श", "ب",
        "中", "ℌ", "ſ", "ｚ", "é", "e\u{301}", "가", "가", "\u{fffe}",
    ];
    for i in 0..1_000_000 {
        let tag = if i < 65536 {
            tag_case(i, &mut seed)
        } else {
            choose(
                &mut seed,
                &[
                    "en",
                    "sv",
                    "fr-CA",
                    "de-u-co-phonebk",
                    "ja",
                    "tr",
                    "es-u-co-trad",
                    "en-u-kn",
                ],
            )
            .to_string()
        };
        let lead = choose(
            &mut seed,
            &["", "a", "a ", "x-", "東", "b\0", "s\r\n", "0", "\u{fffe}"],
        );
        let a = choose(&mut seed, &accents);
        let b = choose(&mut seed, &accents);
        let mut x = format!("{lead}{a}");
        let mut y = format!("{lead}{b}");
        if i % 3 == 1 {
            x.push_str(&format!(
                "{:0width$}",
                step(&mut seed),
                width = [1, 8, 12, 253, 254, 255][(i as usize / 3) % 6]
            ));
            y.push_str(&format!("{}", step(&mut seed)));
        }
        if i % 3 == 2 {
            x.push_str(b);
            y.push_str(a)
        }
        let s = (step(&mut seed) >> 15) as usize % 4;
        let numeric = i % 5 == 1;
        use CollatorSensitivity::*;
        let opt = CollatorOptions {
            sensitivity: [Base, Accent, Case, Variant][s],
            numeric,
        };
        use port::CollatorSensitivity as S;
        let pk = port::CollatorOptions {
            sensitivity: [S::Base, S::Accent, S::Case, S::Variant][s],
            numeric,
        };
        let u = r.compare(&tag, &opt, &x, &y);
        let v = k.compare(&tag, &pk, &x, &y);
        assert_eq!(
            (&u, r.cache_len(), r.formatter_builds()),
            (&v, k.cache_len(), k.formatter_builds()),
            "case {i} {tag:?} {opt:?} {x:?} {y:?}"
        );
        valid += usize::from(u.is_ok());
        calls += 1;
    }
    // Also cross the full audited scalar interval with the affected tailorings.
    let chinese = [
        "zh",
        "zh-Hant",
        "zh-u-co-stroke",
        "zh-u-co-zhuyin",
        "zh-u-co-unihan",
        "yue",
    ];
    let mut wider = 0;
    let mut check = |tag: &str, a: &str, b: &str, strength: usize, numeric: bool| {
        use port::CollatorSensitivity as S;
        use CollatorSensitivity::*;
        let opt = CollatorOptions {
            sensitivity: [Base, Accent, Case, Variant][strength],
            numeric,
        };
        let pk = port::CollatorOptions {
            sensitivity: [S::Base, S::Accent, S::Case, S::Variant][strength],
            numeric,
        };
        let u = r.compare(tag, &opt, a, b);
        let v = k.compare(tag, &pk, a, b);
        assert_eq!(
            (&u, r.cache_len(), r.formatter_builds()),
            (&v, k.cache_len(), k.formatter_builds()),
            "wide {wider} {tag:?} {opt:?} {a:?} {b:?}"
        );
        valid += usize::from(u.is_ok());
        wider += 1;
    };
    for tag in chinese {
        for cp in 0x20..0x3100 {
            let a = char::from_u32(cp).unwrap().to_string();
            for mark in ['\u{31c}', '\u{301}', '\u{323}'] {
                check(tag, &a, &format!("{a}{mark}"), 3, false);
            }
        }
    }
    let locales = [
        "zh",
        "zh-Hant",
        "yue",
        "zh-u-co-stroke",
        "zh-u-co-zhuyin",
        "zh-u-co-unihan",
        "fr-CA",
        "fr",
        "en",
        "und",
        "vi",
        "de",
        "sv",
        "es-u-co-trad",
        "da",
        "lt",
        "tr",
        "ja",
        "th",
        "ko",
        "hu",
        "cs",
        "ar",
        "he",
    ];
    let ranges = [
        (0, 0x100),
        (0x300, 0x70),
        (0x350, 0x20),
        (0x1e00, 256),
        (0x1ebe, 4),
        (0x1ab0, 80),
        (0x1dc0, 64),
        (0xfe00, 48),
        (0x90, 16),
        (0x1100, 256),
        (0x3000, 256),
        (0x4000, 0x6000),
        (0x2000, 256),
        (0xfb00, 256),
        (0x1f300, 1024),
        (0x590, 112),
        (0x900, 128),
        (0x600, 256),
        (0x10000, 0x100000),
        (0xac00, 11172),
        (0x1b00, 128),
        (0x100, 256),
        (0x370, 240),
        (0x400, 256),
    ];
    let mut random = 0xfab1ec011a7e5u64;
    let mut pick = |limit: u32| {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        (random >> 16) as u32 % limit
    };
    for i in 0..1_000_000 {
        let tag = locales[pick(locales.len() as u32) as usize];
        let mut a = String::new();
        let mut b = String::new();
        for j in 0..3 {
            let count = pick(7);
            for _ in 0..count {
                let (base, n) = ranges[pick(ranges.len() as u32) as usize];
                let c = char::from_u32(base + pick(n)).unwrap();
                if j < 2 {
                    a.push(c)
                }
                if j != 1 {
                    b.push(c)
                }
            }
        }
        if i % 2 == 0 {
            b.clone_from(&a);
            for _ in 0..=pick(3) {
                b.push(char::from_u32(768 + pick(112)).unwrap())
            }
        }
        check(tag, &a, &b, pick(4) as usize, pick(2) != 0);
    }
    let mut extension_seed = 0xedc0ffee;
    for _ in 0..1_000_000 {
        let tag = extension_case(&mut extension_seed);
        check(&tag, "a2", "a10", 3, false);
    }
    for tag in ["en", "zh"] {
        for n in [15, 16, 17, 1000, 2000, 4000, 8000, 16000, 32000] {
            let marks: String = ['\u{301}', '\u{31c}', '\u{323}', '\u{302}']
                .into_iter()
                .cycle()
                .take(n)
                .collect();
            check(tag, &format!("E{marks}"), &format!("Ê{marks}"), 3, false);
        }
        let cjk = "中".repeat(1 << 22);
        check(tag, &cjk, &format!("x{cjk}"), 3, false);
    }
    for i in 0..10000 {
        let tag = locales[pick(locales.len() as u32) as usize];
        let mut a = String::new();
        let mut b = String::new();
        for word in [&mut a, &mut b] {
            for _ in 0..40 {
                let (base, n) = ranges[pick(ranges.len() as u32) as usize];
                word.push(char::from_u32(base + pick(n)).unwrap());
            }
        }
        check(tag, &a, &b, i % 4, i % 3 == 0);
    }
    let mut grammar = Grammar(0x1dea5eedc0ffee);
    for i in 0..BCP_CASES {
        let tag = grammar.case(i);
        check(&tag, "a2", "a10", 3, false);
    }
    let mut key_seed = 0x7d09e0a1;
    for _ in 0..KEY_CASES {
        check(&key_case(&mut key_seed), "a2", "a10", 3, false);
    }
    for n in [65536, 65537, 131075] {
        let tag = format!("{}🦀", "a".repeat(n - 4));
        check(&tag, "a", "b", 3, false);
    }
    // Just beyond the former i32::MAX / 16 cutoff. A shared prefix
    // needs very little scratch even when the borrowed input is large.
    let large = "a".repeat((1 << 27) + 1);
    let prefix = large.len() - 1;
    let left = &large[..prefix];
    let opt = CollatorOptions::default();
    let pk = port::CollatorOptions::default();
    let expected = r.compare("en", &opt, left, &large);
    let actual = k.compare("en", &pk, left, &large);
    assert_eq!(
        (&expected, r.cache_len(), r.formatter_builds()),
        (&actual, k.cache_len(), k.formatter_builds()),
        "a repeated {prefix} vs {prefix}+1"
    );
    assert!(expected.is_ok());
    valid += 1;
    calls += 1;
    calls += wider;
    println!("compare {calls} {valid}");
}

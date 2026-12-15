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
    println!("compare {calls} {valid}");
}

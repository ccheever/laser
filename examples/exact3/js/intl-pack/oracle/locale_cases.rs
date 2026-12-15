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

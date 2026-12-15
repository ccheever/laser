use exact_js_intl_pack::*;
mod port {
    mod k {
        include!(env!("K_ABI"));
    }
    include!("pack.inc");
}
fn main() {
    let mut count = 0;
    let mut compare = |locales: Option<&[&str]>, calendars: Option<&[&str]>| {
        let base = pack_base(&PackFilter { locales, calendars });
        let coll = pack_collator(locales);
        for (c, (reference, actual)) in [
            (
                base,
                port::pack_base(&port::PackFilter { locales, calendars }),
            ),
            (coll, port::pack_collator(locales)),
        ]
        .into_iter()
        .enumerate()
        {
            if let (Ok(a), Ok(b)) = (&reference, &actual) {
                let j = a.iter().zip(b).position(|(x, y)| x != y);
                assert!(
                    a == b,
                    "case {count} {locales:?} {calendars:?} {c}: {} vs {} first {j:?}",
                    a.len(),
                    b.len()
                );
                if count < 6 {
                    std::fs::write(format!("{}.blob", count), a).unwrap()
                }
                println!("{count} {}", a.len());
            } else {
                assert_eq!(reference.err(), actual.err());
                println!("{count} error");
            }
            count += 1;
        }
    };
    compare(None, None);
    compare(Some(&["en-US"]), Some(&["gregory"]));
    compare(Some(&[]), Some(&[]));
    compare(Some(&["en-US", "de-DE"]), Some(&["GREGORY"]));
    compare(
        Some(&["es-AR", "pt-AO", "zh-TW", "ff-Adlm-GH", "fr-FR", "sv"]),
        Some(&["islamic", "japanese"]),
    );
    compare(
        Some(&["zh-Hant-HK", "zh-Hans", "zh-Hant", "en-GB", "es-MX"]),
        None,
    );
    compare(
        Some(&[
            "ja-JP-u-ca-buddhist",
            "th",
            "de-AT",
            "hi",
            "en-US-x-private",
        ]),
        Some(&["hijri"]),
    );
    compare(Some(&["und", "und", "zz", "EN-us"]), None);
    compare(Some(&["abc", "x"]), None);
    compare(Some(&["en--GB"]), None);
    compare(Some(&["en-u"]), None);
    compare(Some(&["en-u-ca-roc-u-ca-roc"]), None);
    for raw in [
        "co-b-true-İ",
        "en-b-ab-İ",
        "JJK-a-İ-Z3l9RaXi",
        "vG-j-J4dnx-st_ECY0-e69-kf",
        "en-a-İ",
        "en-a-é",
        "en-x-İ",
        "en-u-İ",
        "en-t-İ",
        "fr-CA-s-İ",
        "en-a-bc_de",
        "en_US",
        "en-a-bc",
        "en-a-ab-_-cd",
        "en-a-ab-________",
        "en-a-ab-_________",
        "en-a-ab-",
        "en-a-İ-u-kn",
        "en-0-İ-abc-u-kn",
        "en-a-ı-ok-K",
        "en-a-_-ab",
        "en-a--ab",
        "en-t-aa-İ-abc",
        "en-u-abc-İ",
        "en-x-aa-İ",
        "en-b-İ-İ",
        "en-u-c8",
        "en-u-aa-b1",
        "en-1901-1901",
        "de-1996-1901-1996",
        "en-t-k0",
        "en-t-en-k0",
        "en-t-en-k0-x",
        "en-t-k0-k1-foo",
        "en-!",
        "en-x-a",
        "en-u-sd-gbsct",
        "en-u-sd-ustx",
        "es-u-sd-mxcmx",
        "zh-u-sd-twfoo",
        "en-001-u-sd-001z",
        "en-u-sd-ustx-abc",
        "en-u-sd-ustx-sd-ustx",
        "de-1996-1901",
        "sl-rozaj-biske-1994",
        "en-t-fr-latn-FR-k0-abc",
        "en-u-ca-roc-u-co-phonebk",
        "en-0-abc",
        "en-u-a",
        "zh-Hant-HK-u-sd-hkxxx",
    ] {
        compare(Some(&[raw]), None);
    }
    let mut seed = 97u32;
    let names = [
        "fr",
        "es-AR",
        "en",
        "ar",
        "de-CH",
        "ja",
        "zh-Hant-MO",
        "pt-BR",
        "ru",
        "it",
        "sv",
        "ko",
        "en-IN",
        "hr",
        "da",
        "fa-IR",
    ];
    for cal in [
        "buddhist",
        "chinese",
        "coptic",
        "dangi",
        "ethiopian",
        "hebrew",
        "indian",
        "japanese",
        "persian",
        "roc",
        "islamic",
        "unknown",
    ] {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        compare(
            Some(&[names[seed as usize % 16], names[(seed >> 8) as usize % 16]]),
            Some(&[cal]),
        );
    }
}

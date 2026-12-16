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
        "en-3-jM-s-h4",
        "en-5-ab-u-kn",
        "en-u-kn-5-ab",
        "en-8-ab-x-cd",
        "en-0-ab-p-cd",
        "es-8-99qg-x-5V-2r5c",
        "en-3-ab-r-cd",
        "en-3-ab-t-cd",
        "en-a-ab-b-cd",
        "zh-9-2Qg-Y",
        "en-3-jM-3-h4",
        "en-s-ab-S-cd",
        "en-0-ab-0-cd",
        "en-z-ab-Z-cd",
        "en-u-kn-U-ca",
        "en-x-8-ab-x",
        "en-9-ab-z-cd",
        "en-9-ab-a-cd",
        "en-0-aa-z-zz",
        "en-0-ab-P-cd",
        "en-p-cd-0-ab",
        "en-1-ab-Q-cd",
        "en-q-cd-1-ab",
        "en-2-ab-R-cd",
        "en-r-cd-2-ab",
        "en-3-ab-S-cd",
        "en-s-cd-3-ab",
        "en-4-ab-T-en",
        "en-t-en-4-ab",
        "en-5-ab-U-kn",
        "en-u-kn-5-ab",
        "en-6-ab-V-cd",
        "en-v-cd-6-ab",
        "en-7-ab-W-cd",
        "en-w-cd-7-ab",
        "en-8-ab-X-cd",
        "en-x-cd-8-ab",
        "en-9-ab-Y-cd",
        "en-y-cd-9-ab",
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

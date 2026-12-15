use exact_js_intl_collator::*;
use exact_js_intl_pack::pack_collator;
mod port {
    mod k {
        include!(env!("K_ABI"));
    }
    include!("collator.inc");
}
fn main() {
    let mut failures = 0;
    for locales in [None, Some(&["en-US"][..])] {
        let bytes = pack_collator(locales).unwrap();
        std::fs::write(
            if locales.is_none() {
                "all.blob"
            } else {
                "en.blob"
            },
            &bytes,
        )
        .unwrap();
        let mut rust = CollatorCatalogue::from_postcard(&bytes).unwrap();
        let mut k = port::CollatorCatalogue::from_postcard(&bytes).unwrap();
        let mut check = |tag: &str, s: usize, numeric: bool, a: &str, b: &str| {
            use CollatorSensitivity::*;
            let opt = CollatorOptions {
                sensitivity: [Base, Accent, Case, Variant][s],
                numeric,
            };
            let pk = port::CollatorOptions {
                sensitivity: [
                    port::CollatorSensitivity::Base,
                    port::CollatorSensitivity::Accent,
                    port::CollatorSensitivity::Case,
                    port::CollatorSensitivity::Variant,
                ][s],
                numeric,
            };
            let x = rust.compare(tag, &opt, a, b);
            let y = k.compare(tag, &pk, a, b);
            println!(
                "{tag:?} {s} {numeric} {a:?} {b:?} {x:?} {} {}",
                rust.formatter_builds(),
                rust.cache_len()
            );
            if x != y
                || rust.cache_len() != k.cache_len()
                || rust.formatter_builds() != k.formatter_builds()
            {
                eprintln!(
                    "{tag:?} {s} {numeric} {a:?} {b:?} expected {x:?} got {y:?}, {} {} vs {} {}",
                    rust.formatter_builds(),
                    rust.cache_len(),
                    k.formatter_builds(),
                    k.cache_len()
                );
                failures += 1;
            }
        };
        if locales.is_some() {
            for n in [50, 500] {
                for _ in 0..n {
                    check("en-US", 0, true, "a2", "a10");
                }
            }
            continue;
        }
        for i in 0..100 {
            check(&format!("en-US-x-v{i}"), 3, false, "a", "b");
        }
        let regions = include!("regions.inc");
        for region in regions {
            check(&format!("en-{region}"), 3, false, "a", "b");
        }
        check("en-US", 3, false, "a", "b");
        check("en-US", 3, true, "item2", "item10");
        check("sv", 3, false, "ö", "z");
        check("en-US", 3, false, "ö", "z");
        for tag in [
            "en",
            "sv",
            "de",
            "fr",
            "es",
            "en-US-u-kn",
            "en-US-t-fr",
            "en-US-x-a",
            "en-US-a-test",
            "en-US-u-kn-false",
        ] {
            for s in 0..4 {
                for (a, b) in [
                    ("", ""),
                    ("", "abc"),
                    ("a", "A"),
                    ("café", "cafe"),
                    ("café", "cafe\u{301}"),
                    ("a2", "a10"),
                    ("Å", "Z"),
                    ("å", "ä"),
                    ("ö", "o"),
                    ("ß", "ss"),
                    ("résumé", "resume"),
                    ("a!", "a?"),
                    ("a0002", "a2"),
                ] {
                    check(tag, s, false, a, b);
                }
            }
        }
        for t in [
            "",
            "x",
            "en_US",
            "en--US",
            "en-u",
            "en-u-ca-roc-u-ca-gregory",
            "en-x",
        ] {
            check(t, 3, false, "a", "a");
        }
        for t in [
            "en-u-kn-true",
            "en-u-foo-bar-kn-true-ca-buddhist",
            "en-u-bar-foo-ca-buddhist-kn",
            "en-u-bar-foo-ca-buddhist-kn-true-kn-false",
            "en-u-ca-roc-kn-x-abcd",
            "en-u-kn-ca-roc",
            "de-1901-1996",
            "de-1996-1901",
            "en-u-aa-b1",
            "en-1901-1901",
            "en-t-fr-latn-US-k0-abc",
            "en-t-k0",
            "en-u-kn-foo",
        ] {
            check(t, 3, false, "file2", "file10");
        }
        for (a, b) in [
            ("٢", "10"),
            ("२", "2"),
            ("３", "٣"),
            ("x०٠2", "x2"),
            ("e\u{301}\u{327}", "e\u{327}\u{301}"),
            ("a\u{344}", "a\u{308}\u{301}"),
            ("a\u{340}", "a\u{300}"),
            ("\u{1d15e}", "\u{1d157}\u{1d165}"),
            ("가", "가"),
            ("각", "각"),
            ("ἄ", "α\u{313}\u{301}"),
        ] {
            check("en", 3, true, a, b);
        }
        let mut seed = 37813u32;
        for i in 0..128 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            check(
                "en-US",
                i % 4,
                i % 3 == 0,
                &format!("file{}", seed % 500),
                &format!("file{}", (seed >> 10) % 1200),
            );
        }
    }
    assert_eq!(failures, 0);
}

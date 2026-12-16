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
        for tag in [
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
        ] {
            check(tag, 3, false, "a", "b");
        }
        let tail = "a".repeat(70);
        check("zh", 0, true, &format!("ı\u{3099}{tail}"), &format!("ä\u{94d}{tail}"));
        let marks = "\u{301}\u{31c}\u{300}".repeat(7);
        let ordered = "\u{31c}".repeat(7) + &"\u{301}\u{300}".repeat(7);
        check("en", 3, false, &format!("e{marks}"), &format!("e{ordered}"));
        check("zh", 3, false, "Ǟ", "Ǟ\u{31c}");
        check(
            "fr-CA",
            2,
            true,
            "\u{bc0a}\u{1ec1}\u{6a2}\u{fe21}\u{3054}\u{90}",
            "\u{bc0a}\u{1ec1}\u{6a2}\u{fe21}\u{3054}\u{90}\u{337}\u{33f}",
        );
        for tag in [
            "zh",
            "zh-Hant",
            "zh-u-co-stroke",
            "zh-u-co-zhuyin",
            "zh-u-co-unihan",
            "yue",
            "en",
            "und",
            "vi",
        ] {
            for s in 0..4 {
                for (a, b) in [
                    ("Ế", "Ế\u{31c}"),
                    ("ế", "ế\u{323}"),
                    ("Ề", "Ề\u{327}"),
                    ("ề", "ề\u{31c}"),
                    ("E\u{302}\u{301}", "Ê\u{301}\u{31c}"),
                    ("aẾ", "aẾ\u{323}"),
                    ("\u{fe03}Ế", "\u{fe03}Ế\u{327}"),
                    ("Ế\u{300}", "Ế\u{31c}"),
                    ("Ê", "Ê\u{31c}"),
                    ("é", "é\u{31c}"),
                ] {
                    check(tag, s, false, a, b);
                    check(tag, s, false, b, a);
                }
            }
        }
        for tag in ["fr-CA", "fr", "en"] {
            for s in 0..4 {
                for (a, b) in [
                    (
                        "\u{fb1b}\u{305a}\u{fe06}\u{92}",
                        "\u{fb1b}\u{305a}\u{fe06}\u{92}\u{32c}",
                    ),
                    (
                        "\u{162}\u{1b65}\u{1e7e}\u{8e}\u{80}",
                        "\u{162}\u{1b65}\u{1e7e}\u{8e}\u{80}\u{30e}",
                    ),
                ] {
                    check(tag, s, false, a, b);
                    check(tag, s, false, b, a);
                }
            }
        }
        // Each change leaves the outer catalogue intact. Check exact errors and publication.
        for (pos, old, new, tag) in [
            (1090331, 0x9e, 0x9c, "en"),
            (1090331, 0x9e, 0x9d, "en"),
            (1099787, 40, 38, "en"),
            (1100295, 100, 101, "en"),
            (1100295, 100, 111, "en"),
            (1090493, 0x9e, 0x9c, "vi"),
            (1090493, 0x9e, 0x9d, "vi"),
            (1090493, 0x9e, 0x00, "vi"),
            (1091691, 25, 57, "vi"),
            (1091701, 1, 17, "en"),
            (1091701, 1, 33, "en"),
            (1091701, 1, 9, "en"),
        ] {
            assert_eq!(bytes[pos], old);
            let mut b = bytes.clone();
            b[pos] = new;
            let mut r = CollatorCatalogue::from_postcard(&b).unwrap();
            let mut k = port::CollatorCatalogue::from_postcard(&b).unwrap();
            let x = r.compare(tag, &CollatorOptions::default(), "a", "b");
            let y = k.compare(tag, &port::CollatorOptions::default(), "a", "b");
            assert_eq!(x, y, "offset {pos} with {new}");
            assert_eq!(
                (r.cache_len(), r.formatter_builds()),
                (k.cache_len(), k.formatter_builds())
            );
        }
        let mut malformed = bytes.clone();
        assert_eq!(&malformed[46911..46913], &[0xf4, 0x3b]);
        malformed[46911] = 0xf3;
        let mut original = CollatorCatalogue::from_postcard(&malformed).unwrap();
        let mut ported = port::CollatorCatalogue::from_postcard(&malformed).unwrap();
        let failure = original
            .compare("en", &CollatorOptions::default(), "a", "b")
            .unwrap_err();
        assert_eq!(
            ported
                .compare("en", &port::CollatorOptions::default(), "a", "b")
                .unwrap_err(),
            failure
        );
        assert_eq!((ported.cache_len(), ported.formatter_builds()), (0, 0));
        for tag in [
            "en",
            "en-u-kf-lower",
            "en-u-kf-upper",
            "da",
            "da-u-kf-false",
        ] {
            check(tag, 3, false, "ᵃ", "A");
        }
        check("en-u-co-emoji", 3, false, "1", "0");
        check("en-u-co-emoji", 3, false, "👩‍👩‍👧", "👩‍💻");
        for invalid in [
            "en-1901-1901-u",
            "en-t-zh-1901-1901-u",
            "en-1901-1901-u-nu-fooo-u",
            "en-t-zh-1901-1901",
        ] {
            check(invalid, 3, false, "a", "b");
        }
        check("en-!", 3, false, "a", "b");
        check("fr-CA", 3, false, "é\u{fffe}e", "e\u{fffe}é");
        for marker in [
            0xee2aab00u32,
            0x1b97d363,
            0x77f84ee8,
            0x6819b266,
            0x96bbc16b,
            0xbe508063,
            0xc26da1f2,
            0x011ad855,
            0x232d47c9,
        ] {
            let mut damaged = bytes.clone();
            let at = damaged
                .windows(4)
                .rposition(|w| w == marker.to_be_bytes())
                .unwrap();
            damaged[at] ^= 1;
            let mut original = CollatorCatalogue::from_postcard(&damaged).unwrap();
            let mut ported = port::CollatorCatalogue::from_postcard(&damaged).unwrap();
            let x = original
                .compare("ja", &CollatorOptions::default(), "a", "b")
                .unwrap_err();
            let y = ported
                .compare("ja", &port::CollatorOptions::default(), "a", "b")
                .unwrap_err();
            assert_eq!(x, y);
            assert_eq!((ported.cache_len(), ported.formatter_builds()), (0, 0));
        }
        for (a, b) in [
            ("73", "74"),
            ("10233", "10234"),
            ("1042489", "1042490"),
            ("1042490", "1042500"),
            ("10000000", "10000001"),
            ("999999999999999", "1000000000000000"),
        ] {
            check("en", 3, true, a, b);
        }
        check("en", 0, true, &"9".repeat(254), &"1".repeat(255));
        check("en", 0, true, &"8".repeat(255), &"8".repeat(256));
        check("lt", 3, false, "i\u{307}\u{301}", "i\u{301}");
        check("sv", 3, false, "a\u{327}\u{30a}", "å\u{327}");
        check("sv", 0, false, "a\u{327}\u{30a}", "z");
        check("en", 3, false, "\u{378}", "\u{379}");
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
        for (locale, a, b) in [
            ("hu", "dzs", "dzz"),
            ("hu", "cs", "cz"),
            ("es-u-co-trad", "ch", "cz"),
            ("cs", "ch", "h"),
            ("sk", "ch", "i"),
            ("de-u-co-phonebk", "ö", "oe"),
            ("ca", "l·l", "ll"),
            ("da", "aa", "z"),
            ("en-u-kf-upper", "A", "a"),
            ("da", "A", "a"),
            ("da-u-kf-lower", "A", "a"),
            ("fr-CA", "côte", "coté"),
            ("fr", "côte", "coté"),
            ("ru", "я", "A"),
            ("en", "я", "A"),
            ("el", "Ω", "a"),
            ("ja", "あ", "b"),
            ("th", "a b", "ab"),
            ("th", "abc", "a-bc"),
        ] {
            for s in 0..4 {
                check(locale, s, false, a, b);
            }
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

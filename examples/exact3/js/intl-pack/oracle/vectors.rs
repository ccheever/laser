use exact_js_intl_pack::*;
fn main() {
    writer();
    println!("\n@export_abi\npub fn test_jp_languages() -> bool:\n\tfacets no_gc, fuel");
    for name in [
        "en-US",
        "abc",
        "en",
        "zh-Hant",
        "en_US",
        "und",
        "",
        "x",
        "a23",
        "123",
        "abcd",
        "not a locale!!!",
    ] {
        let locales = [name];
        let coll = pack_collator(Some(&locales));
        let base = pack_base(&PackFilter {
            locales: Some(&locales),
            calendars: None,
        });
        assert_eq!(base.as_ref().err(), coll.as_ref().err());
        if let Err(msg) = &base {
            assert_eq!(
                msg,
                &format!("invalid app.json locale `{name}`: The given language subtag is invalid")
            );
        }
        println!(
            "\tif jp_language(b{name:?})!={}: return false",
            base.is_ok()
        );
    }
    println!("\treturn true");
}
fn lit(b: &[u8]) -> String {
    format!(
        "b\"{}\"",
        b.iter().map(|x| format!("\\x{x:02x}")).collect::<String>()
    )
}
fn writer() {
    use exact_js_intl_catalogue::BlobBuilder;
    use icu_decimal::provider::{DecimalCompactShortV1, DecimalSymbolsV1};
    use icu_provider::DataMarker;
    for (i, tag) in ["", "en-US", "de-DE", "fr", "EN-us-x-y", "zh-Hant-HK"]
        .iter()
        .enumerate()
    {
        let mut b = BlobBuilder::new();
        for marker in [DecimalCompactShortV1::INFO, DecimalSymbolsV1::INFO] {
            b.register_marker(marker);
            for (loc, x) in [("und", 11u8), ("en", 42), ("de", 42), ("zh-Hant", 49)] {
                if i == 0
                    || loc == "und"
                    || loc == "en" && (i == 1 || i == 4)
                    || loc == "de" && i == 2
                    || loc == "zh-Hant" && i == 5
                {
                    b.insert_entry(marker, Some(u64::MAX), loc, "", vec![x, 255]);
                }
            }
        }
        let blob = b.finish().unwrap();
        println!("\n@export_abi\npub fn test_jp_pack_{i}() -> bool:\n\tfacets no_gc, fuel");
        println!(
            "\tif not jp_replay(tag: b{tag:?}, want: {}): return false\n\treturn true",
            lit(&blob)
        );
    }
    for (i, name) in [
        "gregory",
        "BUDDHIST",
        "chinese",
        "coptic",
        "dangi",
        "ethiopian",
        "hebrew",
        "indian",
        "islamic",
        "japanese",
        "persian",
        "roc",
        "hijri",
        "gregorian",
    ]
    .iter()
    .enumerate()
    {
        let blob = pack_base(&PackFilter {
            locales: Some(&[]),
            calendars: Some(&[name]),
        })
        .unwrap();
        let mask = if i == 13 {
            0
        } else if i == 12 {
            256
        } else {
            1 << i
        };
        println!("\n@export_abi\npub fn test_jp_calendar_{i}() -> bool:\n\tif jp_calendar(b{name:?})!={mask}: return false");
        let p = exact_js_intl_catalogue::PostcardBlobProvider::from_bytes(&blob).unwrap();
        println!("\tvar count: u32=0\n\tfor j in 0..<91:\n\t\tif jp_enabled(coll: false, calendar: {mask}, marker: j): count+=1\n\tif count!={}: return false\n\treturn true",p.marker_count());
    }
}

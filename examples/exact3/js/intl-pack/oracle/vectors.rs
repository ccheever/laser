use exact_js_intl_pack::*;
fn main() {
    writer();
    payloads();
    errors();
    components();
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

fn errors() {
    for (i, tag) in [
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
    ]
    .into_iter()
    .enumerate()
    {
        let locales = [tag];
        let input = lit(tag.as_bytes());
        let got = pack_collator(Some(&locales));
        if let Err(message) = got {
            println!("\n@export_abi\npub fn test_jp_error_{i}() -> bool:\n\tfacets no_gc, fuel");
            println!("\tvar keep: FixedArray[u8, 1024]=fixed_new()\n\tvar text: FixedArray[u8, 160]=fixed_new()");
            println!("\tlet code=jp_add(tag: {input}, edit keep: keep.as_mut_slice())");
            println!("\tlet n=jp_locale_error(collator: false, tag: {input}, status: code, edit dst: text.as_mut_slice())");
            println!(
                "\tif n!={}: return false\n\treturn text.as_slice().eq_at(0,{})",
                message.len(),
                lit(message.as_bytes())
            );
        } else {
            println!("\n@export_abi\npub fn test_jp_accept_{i}() -> bool:\n\tfacets no_gc, fuel");
            println!("\tvar keep: FixedArray[u8, 1024]=fixed_new()\n\treturn jp_add(tag: {input}, edit keep: keep.as_mut_slice())==0");
        }
    }
}

fn payloads() {
    for (i, len) in [0u32, 1, 109, 110, 111, 112, 113, 114, 127, 128, 255]
        .into_iter()
        .enumerate()
    {
        let text = "a".repeat(len as usize);
        let value = (0xfdu8, u64::MAX, text, Some(300u16), vec![1u8, 128u8]);
        let encoded = postcard::to_allocvec(&value).unwrap();
        let mut fields = vec![0, 0xfd, 1];
        fields.extend_from_slice(&u64::MAX.to_le_bytes());
        fields.push(3);
        fields.extend_from_slice(&len.to_le_bytes());
        fields.extend_from_slice(value.2.as_bytes());
        fields.extend_from_slice(&[8, 1, 1]);
        fields.extend_from_slice(&300u64.to_le_bytes());
        fields.extend_from_slice(&[4, 2, 0, 0, 0, 0, 1, 0, 128]);
        println!("\n@export_abi\npub fn test_jp_payload_{i}() -> bool:\n\tfacets no_gc, fuel");
        let want = postcard::to_allocvec(&encoded).unwrap();
        println!(
            "\treturn jp_check_payload(raw: {}, want: {})",
            lit(&fields),
            lit(&want)
        );
    }
}

// A filter can select the same catalogue rows even when the parser loses a
// subdivision. Inspect ICU's projection before looking up provider data.
fn components() {
    fn word(s: &str) -> u64 {
        let mut bytes = [0; 8];
        bytes[..s.len()].copy_from_slice(s.as_bytes());
        u64::from_le_bytes(bytes)
    }
    for (i, tag) in [
        "en-0abc",
        "en-1abc",
        "en-9abc",
        "en-a1bc",
        "en-0ab",
        "en-0abcd",
        "en-u-sd-ustx",
        "en-u-sd-ustx-sd-ustx",
        "en-u-sd-ustx-sd-gbsct",
        "en-u-sd-gbsct-sd-ustx",
        "en-u-sd-true",
        "en-u-sd-true-ustx",
        "en-u-sd-usx",
        "en-u-sd-us",
        "en-t-h0-k0-abc",
        "en-t-h0-abc-k0-abc",
        "en-x-ab",
        "en-x-ab-İ",
    ]
    .into_iter()
    .enumerate()
    {
        let locale = tag.parse::<icu_locale_core::Locale>();
        let actual = pack_collator(Some(&[tag]));
        assert_eq!(locale.is_ok(), actual.is_ok());
        println!("\n@export_abi\npub fn test_jp_components_{i}() -> bool:\n\tfacets no_gc, fuel");
        println!("\tvar loc=IntlTag(lang: 0, script: 0, region: 0, variant: 0, sd: 0)");
        println!(
            "\tlet result=jp_parse(tag: {}, edit loc:)",
            lit(tag.as_bytes())
        );
        if let Ok(loc) = locale {
            let dl = icu_provider::DataLocale::from(&loc);
            let sd = dl.subdivision.map_or(0, |v| word(v.as_str()));
            let reg = dl.region.map_or(0, |v| word(v.as_str()));
            let var = dl.variant.map_or(0, |v| word(v.as_str()));
            println!(
                "\treturn result==0 and loc.sd=={sd} and loc.region=={reg} and loc.variant=={var}"
            );
        } else {
            let err = actual.unwrap_err();
            let status = if err.ends_with("Invalid extension") {
                3
            } else {
                assert!(err.ends_with("Invalid subtag"), "{err}");
                2
            };
            println!("\treturn result=={status}");
        }
    }
}

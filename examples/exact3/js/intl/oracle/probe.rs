// The same public consumer runs once against each crate.
use exact_js_intl_catalogue::*;
fn provider_calls() {
    use icu_provider::buf::BufferMarker;
    use icu_provider::prelude::*;
    fn marker(name: &'static str) -> DataMarkerInfo {
        DataMarkerInfo::from_id(icu_provider::marker::DataMarkerId::from_name(name).unwrap())
    }

    let m = marker("IntlTestV1");
    let empty = marker("IntlEmptyV1");
    let mut builder = BlobBuilder::default();
    builder.register_marker(empty);
    builder.register_marker(m);
    builder.insert_entry(m, Some(42), "und", "", vec![0xff, 1]);
    builder.insert_entry(m, Some(43), "en", "attr", b"first".to_vec());
    builder.insert_entry(m, None, "en", "attr", vec![0xff, 1]);
    let bytes = builder.finish().unwrap();
    let p = PostcardBlobProvider::from_bytes(&bytes).unwrap();
    println!(
        "wire {bytes:?} {} {} {:?}",
        p.marker_count(),
        p.unique_payload_count(),
        p.marker_byte_breakdown()
    );
    for (info, locale, attr, prefix) in [
        (m, "en", "at", true),
        (m, "en", "at", false),
        (m, "en", "attr", false),
        (m, "fr", "", false),
        (empty, "und", "", false),
        (marker("IntlMissingV1"), "en", "attr", false),
    ] {
        let loc = locale.parse().unwrap();
        let mut req = DataRequest::default();
        req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
            DataMarkerAttributes::try_from_str(attr).unwrap(),
            &loc,
        );
        req.metadata.attributes_prefix_match = prefix;
        match DynamicDataProvider::<BufferMarker>::load_data(&p, info, req) {
            Ok(r) => println!(
                "load {locale} {attr} {prefix} {:?} {:?} {:?}",
                r.metadata.checksum,
                r.metadata.locale,
                r.payload.get()
            ),
            Err(e) => println!("load {locale} {attr} {prefix} {:?}", e.kind),
        }
    }
    println!(
        "defaults {:?} {:?} {:?} {}",
        NumberNotation::default(),
        NumberOptions::default(),
        DateTimeOptions::default(),
        MAX_FORMATTER_CACHE_ENTRIES
    );
}

fn precedence(raw: &[u8]) {
    let mut cat = IntlCatalogue::from_postcard(raw).unwrap();
    for (zone, tag, ms) in [
        ("No/Such_Zone", "!", i64::MAX),
        ("UTC", "!", i64::MAX),
        ("UTC", "!", 0),
        ("UTC", "en", -8334601228800001),
        ("UTC", "en", -8334601228800000),
        ("UTC", "en", 8210266876799999),
        ("UTC", "en", 8210266876800000),
        ("UTC", "!", -377705116800001),
        ("UTC", "en", -377705116800001),
        ("UTC", "en", -377705116800000),
        ("UTC", "en", 253402300799999),
        ("UTC", "en", 253402300800000),
        ("America/Los_Angeles", "en", 253402300800000),
        ("Asia/Kolkata", "en", 253402300799999),
    ] {
        let opts = DateTimeOptions {
            time_zone: Some(zone.to_owned()),
            ..Default::default()
        };
        println!(
            "bounds {zone} {tag} {ms} {:?} {:?} {}",
            cat.format_datetime(tag, &opts, ms),
            cat.cache_len(),
            cat.formatter_builds()
        );
    }
    let bad = NumberOptions {
        style: NumberStyle::Currency {
            code: "?".to_owned(),
            display: CurrencyDisplay::Symbol,
        },
        ..Default::default()
    };
    for tag in ["!", "en"] {
        println!(
            "bad options {tag} {:?} {:?} {:?} {:?}",
            cat.format_number(tag, &bad, f64::NAN),
            cat.select_plural(tag, PluralKind::Ordinal, f64::NAN),
            cat.format_relative_time(
                tag,
                RelativeUnit::Day,
                RelativeWidth::Long,
                RelativeNumeric::Always,
                f64::INFINITY
            ),
            cat.cache_len()
        );
    }
}

fn main() {
    println!("equal {}", NumberOptions::default() == NumberOptions::default());
    let raw = std::fs::read(std::env::var("INTL_ASSET").unwrap()).unwrap();
    provider_calls();
    dfa_starts(&raw);
    zones(&raw);
    audit_cases(&raw);
    precedence(&raw);

    // The stock English pattern uses decimal years. Also drive ICU's
    // Roman year override through the complete public formatter.
    let mut roman = raw.clone();
    let field = b"\x80\x20\x03\0\0 \x80\x40\x01\0\0,\0\0 \x80\x10\x01";
    let pos = roman.windows(field.len()).position(|v| v == field).unwrap();
    roman[pos + field.len() - 1] = 20;
    let mut styled = IntlCatalogue::from_postcard(&roman).unwrap();
    for epoch in [
        0,
        1704067200000,
        64060588800000,
        95617583999999,
        95617584000000,
    ] {
        let text = styled
            .format_datetime("en", &DateTimeOptions::default(), epoch)
            .unwrap();
        println!("roman {epoch} {text:?}");
    }

    let mut c = IntlCatalogue::from_postcard(&raw).unwrap();
    println!(
        "{} {}",
        c.provider().marker_count(),
        c.provider().unique_payload_count()
    );
    for tag in [
        "en-US",
        "pt-PT",
        "de-DE",
        "es",
        "ar-u-nu-arab",
        "hi-IN-u-nu-deva",
        "tr",
        "ru",
        "zh-TW",
        "fr",
        "pl",
        "ja-JP",
    ] {
        for style in [NumberStyle::Decimal, NumberStyle::Percent] {
            for x in [
                0.5,
                1234567.8912,
                -0.005,
                -12.345,
                f64::NAN,
                f64::NEG_INFINITY,
            ] {
                println!(
                    "number {tag} {x} {:?}",
                    c.format_number(
                        tag,
                        &NumberOptions {
                            style: style.clone(),
                            ..Default::default()
                        },
                        x
                    )
                    .unwrap()
                );
            }
        }
        for kind in [PluralKind::Cardinal, PluralKind::Ordinal] {
            for x in [1., 0., 2., 3., 11., 101., -2.4, f64::NAN] {
                println!(
                    "plural {tag} {kind:?} {x} {}",
                    c.select_plural(tag, kind, x).unwrap()
                );
            }
        }
        for kind in [ListKind::Conjunction, ListKind::Disjunction, ListKind::Unit] {
            for width in [ListWidth::Long, ListWidth::Short, ListWidth::Narrow] {
                for items in [&["x", "isla"][..], &["y", "z", "oso"]] {
                    println!(
                        "list {tag} {kind:?} {width:?} {:?}",
                        c.format_list(tag, kind, width, items).unwrap()
                    );
                }
            }
        }
        for unit in [
            RelativeUnit::Second,
            RelativeUnit::Minute,
            RelativeUnit::Hour,
            RelativeUnit::Day,
            RelativeUnit::Week,
            RelativeUnit::Month,
            RelativeUnit::Quarter,
            RelativeUnit::Year,
        ] {
            for width in [
                RelativeWidth::Long,
                RelativeWidth::Short,
                RelativeWidth::Narrow,
            ] {
                for x in [-1., 0., 1., 2.5] {
                    println!(
                        "relative {tag} {unit:?} {width:?} {x} {:?}",
                        c.format_relative_time(tag, unit, width, RelativeNumeric::Auto, x)
                            .unwrap()
                    );
                }
            }
        }
        println!(
            "case {tag} {:?} {:?}",
            c.to_locale_upper_case(tag, "i Straße").unwrap(),
            c.to_locale_lower_case(tag, "I İ ΣΟΣ").unwrap()
        );
        println!("counts {tag} {} {:?}", c.formatter_builds(), c.cache_len());
    }
    for tag in ["en-US", "de", "fr", "ja"] {
        for notation in [
            NumberNotation::Standard,
            NumberNotation::CompactShort,
            NumberNotation::CompactLong,
        ] {
            for style in [
                NumberStyle::Decimal,
                NumberStyle::Percent,
                NumberStyle::Currency {
                    code: "usd".into(),
                    display: CurrencyDisplay::Symbol,
                },
                NumberStyle::Currency {
                    code: "JPY".into(),
                    display: CurrencyDisplay::Code,
                },
                NumberStyle::Currency {
                    code: "EUR".into(),
                    display: CurrencyDisplay::NarrowSymbol,
                },
            ] {
                for x in [
                    0.5,
                    0.825,
                    1234.56,
                    12300.,
                    9274743.,
                    -1200.,
                    f64::NAN,
                    f64::NEG_INFINITY,
                ] {
                    println!(
                        "notation {tag} {notation:?} {style:?} {x} {:?}",
                        c.format_number(
                            tag,
                            &NumberOptions {
                                style: style.clone(),
                                notation,
                                ..Default::default()
                            },
                            x
                        )
                        .unwrap()
                    );
                }
            }
        }
    }
    for i in 0..100 {
        for tag in [format!("en-US-x-v{i}"), format!("en-{i:03}")] {
            c.validate_number_options(&tag, &Default::default())
                .unwrap();
            println!("step {tag} {} {:?}", c.formatter_builds(), c.cache_len());
        }
    }
    for tag in [
        "bad locale!!!",
        "en-US",
        "en-u-nu-arab",
        "en-X-a",
        "en_US",
        "fr-CA",
        "not-a-locale",
        "en-u-ca-gregory",
    ] {
        println!("valid {tag} {:?}", c.validate_locale(tag));
    }

    use StyleLength::*;
    for tag in [
        "en-US",
        "fr",
        "de",
        "ja",
        "ar",
        "es",
        "zh",
        "hi",
        "ru",
        "pl",
        "en-u-nu-arab",
    ] {
        for (d, t, z) in [
            (Some(Full), None, None),
            (Some(Medium), None, None),
            (Some(Short), None, None),
            (Some(Long), Some(Medium), None),
            (None, Some(Short), None),
            (None, Some(Medium), Some("UTC")),
            (Some(Medium), Some(Short), Some("America/Los_Angeles")),
            (Some(Medium), Some(Short), Some("Asia/Kolkata")),
            (Some(Short), Some(Long), Some("Europe/Berlin")),
            (Some(Full), Some(Full), Some("America/New_York")),
            (Some(Medium), None, Some("Asia/Tokyo")),
            (None, None, None),
        ] {
            let opts = DateTimeOptions {
                date_style: d,
                time_style: t,
                time_zone: z.map(String::from),
            };
            for ts in [
                -1,
                0,
                1583020799123,
                1710064799999,
                1710064800000,
                1730624400000,
                4102444800000,
            ] {
                println!(
                    "date {tag} {d:?} {t:?} {z:?} {ts} {:?}",
                    c.format_datetime(tag, &opts, ts)
                );
            }
        }
        println!(
            "date builds {tag} {} {:?}",
            c.formatter_builds(),
            c.cache_len()
        );
    }
    for z in ["UTC", "utc", "Bogus", "Etc/GMT+5", "America/Denver", ""] {
        let opts = DateTimeOptions {
            time_zone: Some(z.into()),
            ..Default::default()
        };
        println!(
            "zone {z} {:?} {:?}",
            c.validate_datetime_options("en", &opts),
            c.format_datetime("en", &opts, i64::MAX)
        );
    }

    for tag in [
        "en-u-hc-h23",
        "en-u-hc-h11",
        "fr-u-hc-h12",
        "en-u-nu-arab-hc-h23",
        "en-u-ca-gregory-nu-arab",
        "en-u-ca-iso8601",
        "en-u-ca-buddhist",
        "fa",
        "th-TH",
        "en-u-ca-chinese",
    ] {
        let options = DateTimeOptions {
            date_style: Some(Medium),
            time_style: Some(Medium),
            time_zone: None,
        };
        let valid = c.validate_datetime_options(tag, &options).is_ok();
        println!(
            "options {tag} {valid} {:?} {}",
            c.format_datetime(tag, &options, 0).ok(),
            c.formatter_builds()
        );
    }
    for code in ["usd", "123", "U00", "abcd", "€", "xx", "ABC"] {
        let options = NumberOptions {
            style: NumberStyle::Currency {
                code: code.to_string(),
                display: CurrencyDisplay::Code,
            },
            ..Default::default()
        };
        println!("iso {code} {:?}", c.validate_number_options("en", &options));
    }
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        println!(
            "nonfinite {:?}",
            c.format_relative_time(
                "en",
                RelativeUnit::Day,
                RelativeWidth::Long,
                RelativeNumeric::Auto,
                v
            )
        );
    }
    for tag in ["en", "el", "lt", "hy", "az", "tr"] {
        for text in [
            "Iİ iı i\u{307} I\u{328}\u{307}",
            "I\u{301} J\u{300} Į\u{308} ÌÍĨ",
            "ևßﬃ 𐐀𐐷",
            "Μάιος ή Ή και άυλος ῳ",
            "ΑΣ ΟΣΟ Α'Σ α\u{301}ι Ι\u{308}",
        ] {
            println!(
                "special {tag} {text} {:?} {:?}",
                c.to_locale_upper_case(tag, text),
                c.to_locale_lower_case(tag, text)
            );
        }
    }
    let mut tag = String::from("en");
    for n in 0..70 {
        tag.push_str(&format!("-aaaa{n:03}"));
    }
    println!(
        "long-key {:?} {:?}",
        c.validate_locale(&tag),
        c.validate_number_options(&tag, &Default::default())
    );
    for tag in ["en-u-ca-chinese", "en-u-ca-buddhist"] {
        println!(
            "missing {:?}",
            c.validate_datetime_options(tag, &DateTimeOptions::default())
        );
    }
    let mut broken = raw.clone();
    let zero = b"\x010\x011\x012\x013\x014\x015\x016\x017\x018\x019";
    let i = broken.windows(zero.len()).position(|w| w == zero).unwrap();
    broken[i] = 255;
    let mut bad = IntlCatalogue::from_postcard(&broken).unwrap();
    println!(
        "digits {:?}",
        bad.validate_number_options("en", &NumberOptions::default())
    );
    let empty = BlobBuilder::new().finish().unwrap();
    println!("empty {:?}", IntlCatalogue::from_postcard(&empty).err());
    for (category, prefix) in [
        (
            3,
            b"\x02, \x02\x02, \x06, and \x06\x00\x01\x05 and \x05\x00".as_slice(),
        ),
        (2, b"\x00\x01\x1e\x02\x00\x0d\x00\xc1\x00\x00\x00\x00\x01"),
    ] {
        let mut broken = raw.clone();
        let p = broken
            .windows(prefix.len())
            .position(|v| v == prefix)
            .unwrap();
        broken[p] = 255;
        let mut bad = IntlCatalogue::from_postcard(&broken).unwrap();
        let result = if category == 3 {
            bad.validate_list_options("en", ListKind::Conjunction, ListWidth::Long)
        } else {
            bad.validate_plural_options("en", PluralKind::Cardinal)
        };
        assert!(result.is_err());
        println!(
            "corrupt {category} {result:?} {:?} {}",
            bad.cache_len(),
            bad.formatter_builds()
        );
    }

    for (category, prefix, offset) in [
        (
            "percent",
            b"\x03\x03\x02\x25\x02\x01\x25\x01\x7e\x01\x2d\x01\x2b".as_slice(),
            0,
        ),
        (
            "compact",
            b"\x18\x04\x00\x04\x00\x08\x00\x0c\x00\x03\x00\x01\x4b\x06\x00\x01\x4d\x09\x00\x01"
                .as_slice(),
            0,
        ),
        (
            "currency",
            b"\x18\x04\x00\x02\x00\x06\x00\x0a\x00\x03\x02\x03\x06\xc2\xa0\x05\x04\x28\x29\x05"
                .as_slice(),
            0,
        ),
        (
            "day",
            b"\x01\x1c\x03\x00\x09\x00\x0e\x00\x79\x65\x73\x74\x65\x72\x64\x61\x79\x74\x6f\x64"
                .as_slice(),
            1,
        ),
        (
            "date",
            b"\x83\xb0\x7d\x9c\x01\x07\x00\x13\x00\x26\x00\x36\x00\x46\x00\x5f\x00\x78\x00\x00"
                .as_slice(),
            3,
        ),
        (
            "time",
            b"\x90\xe9\x36\x36\x03\x00\x0a\x00\x1a\x00\x01\x80\x71\x01\x00\x20\x2f\x80\x60\x01"
                .as_slice(),
            3,
        ),
        (
            "symbols",
            b"\x0e\x01\x01\x02\x02\x03\x04\x2d\x2b\x2e\x2c\x6c\x61\x74\x6e\x03\x03\x01".as_slice(),
            0,
        ),
        (
            "compact-row",
            b"\x18\x04\x00\x04\x00\x08\x00\x0c\x00\x03\x00\x01\x4b\x06\x00\x01\x4d\x09\x00\x01"
                .as_slice(),
            3,
        ),
        (
            "percent-text",
            b"\x03\x03\x02\x25\x02\x01\x25\x01\x7e\x01\x2d\x01\x2b".as_slice(),
            2,
        ),
    ] {
        let mut broken = raw.clone();
        let at = broken
            .windows(prefix.len())
            .position(|v| v == prefix)
            .unwrap();
        broken[at + offset] = 255;
        let mut bad = IntlCatalogue::from_postcard(&broken).unwrap();
        let result = match category {
            "percent" | "percent-text" => bad.validate_number_options(
                "en",
                &NumberOptions {
                    style: NumberStyle::Percent,
                    ..Default::default()
                },
            ),
            "compact" | "compact-row" => bad.validate_number_options(
                "en",
                &NumberOptions {
                    notation: NumberNotation::CompactShort,
                    ..Default::default()
                },
            ),
            "currency" => bad.validate_number_options(
                "en",
                &NumberOptions {
                    style: NumberStyle::Currency {
                        code: "USD".into(),
                        display: CurrencyDisplay::Symbol,
                    },
                    ..Default::default()
                },
            ),
            "day" => bad
                .format_relative_time(
                    "en",
                    RelativeUnit::Day,
                    RelativeWidth::Long,
                    RelativeNumeric::Auto,
                    2.,
                )
                .map(|_| ()),
            "date" => bad.validate_datetime_options("en", &DateTimeOptions::default()),
            "time" => bad.validate_datetime_options(
                "en",
                &DateTimeOptions {
                    time_style: Some(StyleLength::Short),
                    ..Default::default()
                },
            ),
            _ => bad.validate_number_options("en", &NumberOptions::default()),
        };
        assert!(result.is_err());
        println!(
            "corrupt {category} {result:?} {:?} {}",
            bad.cache_len(),
            bad.formatter_builds()
        );
    }
    // Keep the marker directory intact and enlarge one length-prefixed
    // payload at a time. Postcard references payloads by ordinal.
    let replace = |original: &[u8], payload: Vec<u8>| {
        let mut bytes = raw.clone();
        let at = bytes
            .windows(original.len())
            .position(|v| v == original)
            .unwrap();
        let mut size = payload.len();
        let mut frame = Vec::new();
        while size >= 128 {
            frame.push((size as u8) | 128);
            size >>= 7;
        }
        frame.push(size as u8);
        frame.extend(payload);
        bytes.splice(at..at + original.len(), frame);
        IntlCatalogue::from_postcard(&bytes).unwrap()
    };
    let mut symbols = b"\x88\x02\x01\x01\x02\x02\x03\xfe-+.".to_vec();
    symbols.extend([b','; 251]);
    symbols.extend_from_slice(b"latn\x03\x03\x01");
    let mut wide = replace(
        b"\x12\x0e\x01\x01\x02\x02\x03\x04-+.,latn\x03\x03\x01",
        symbols,
    );
    let number = wide
        .format_number(
            "en",
            &NumberOptions {
                style: NumberStyle::Percent,
                ..Default::default()
            },
            1e60,
        )
        .unwrap();
    assert_eq!(number.len(), 5084);
    println!(
        "wide percent {number} {:?} {}",
        wide.cache_len(),
        wide.formatter_builds()
    );

    // Make the first day period 514 bytes longer. All three subsequent
    // offsets and both enclosing lengths move by the same amount.
    let mut names = b"\x9a\x04\x04\x00\x04\x02\x06\x02\x0a\x02".to_vec();
    names.extend([b'A'; 514]);
    names.extend_from_slice(b"AMPMnoonmidnight");
    let mut wide = replace(
        b"\x19\x18\x04\x00\x02\x00\x04\x00\x08\x00AMPMnoonmidnight",
        names,
    );
    let date = wide
        .format_datetime(
            "en",
            &DateTimeOptions {
                date_style: Some(StyleLength::Medium),
                time_style: Some(StyleLength::Short),
                time_zone: None,
            },
            0,
        )
        .unwrap();
    assert!(date.len() > 512);
    println!(
        "wide clock {date} {:?} {}",
        wide.cache_len(),
        wide.formatter_builds()
    );
    // Fill the FIFO past the adapter's initial pool, then revisit both
    // ends and force compaction without promoting hits.
    let mut large = IntlCatalogue::from_postcard(&raw).unwrap();
    for i in (0..67).chain([66, 3, 4, 1, 3, 1]) {
        let mut tag = format!("en-{i:03}");
        for k in 0..360 {
            tag.push_str(&format!("-aaaa{k:03}"));
        }
        let result = large.validate_number_options(&tag, &NumberOptions::default());
        println!(
            "key {i} {} {result:?} {:?} {}",
            tag.len(),
            large.cache_len(),
            large.formatter_builds()
        );
    }
    for start in (0..0x110000).step_by(1024) {
        let s: String = (start..start + 1024).filter_map(char::from_u32).collect();
        println!(
            "scalars {start} {:?} {:?}",
            c.to_locale_upper_case("en", &s).unwrap().as_bytes(),
            c.to_locale_lower_case("en", &s).unwrap().as_bytes()
        );
    }
}

fn audit_cases(raw: &[u8]) {
    let cat = IntlCatalogue::from_postcard(raw).unwrap();
    for tag in [
        "en-0-abc-p-def",
        "en-1-abc-q-def",
        "en-9-abc-y-def",
        "en-p-abc-0-def",
        "eQ-Od-6-qo-v-VWGS-4-Rp-t-wZf-u-sU1",
        "en-t-en-1996-1996",
        "ui-fIBE-1996-2o0W-t-en-1996-1996-p4-zNnm-x-c",
        "ba-",
        "LbA-fonipa-9jGE-fonipa-d-8-MPn-x-BdV",
        "UmB-ZvJG-1996-fonipa-1996-l-xUbixUFq-1-Xxao-q-WOE-Y",
        "DP-AThz-bNCh5-56xs-4-Kf-t-Pa-u-ytU-nu-S1e7fz-P0-nu-m4umJx-Wb-d0",
        "zzb-.-_B /.",
        "en-abcdefgh",
        "en-abcdefghi",
        "en-abcde-ABCDE",
        "en-t-EN-abcde-ABCDE-h0-hello",
        "en-u-ab-true-foo",
        "en-u-nu-arab-nu-latn",
        "en-u-nu-true",
        "en-u-abc-abc-kf-upper",
        "en-t-en-abcde-1996",
        "en-u-aa-!",
        "en-t-en-abcde-abcde-!",
        "en-p-tt-P-ab",
        "en-0-abc-0-def",
        "en-8-abc-x-def",
        "en-4-abc-t-de",
        "en-5-abc-u-nu-latn",
        "en-6-abc-v-wxyz",
        "en-a-abcdefghi",
        "en-x-abcdefghi",
    ] {
        println!(
            "locale {tag:?} {:?} {:?}",
            cat.validate_locale(tag),
            cat.to_locale_upper_case(tag, "abc")
        );
    }
    let dir = std::path::PathBuf::from(std::env::var("INTL_ASSET").unwrap());
    for file in ["absent.bin", "minimal.bin"] {
        let data = std::fs::read(dir.with_file_name(file)).unwrap();
        match IntlCatalogue::from_postcard(&data) {
            Err(err) => println!("open {file} {err}"),
            Ok(mut small) => {
                println!("open {file} ok");
                for tag in ["en-us-x-foo", "en-latn-us-u-hc-h12-nu-arab", "FR-t-de"] {
                    for notation in [
                        NumberNotation::Standard,
                        NumberNotation::CompactShort,
                        NumberNotation::CompactLong,
                    ] {
                        for style in [
                            NumberStyle::Decimal,
                            NumberStyle::Percent,
                            NumberStyle::Currency {
                                code: "usd".into(),
                                display: CurrencyDisplay::Symbol,
                            },
                            NumberStyle::Currency {
                                code: "usd".into(),
                                display: CurrencyDisplay::Code,
                            },
                        ] {
                            let opts = NumberOptions {
                                style,
                                notation,
                                ..Default::default()
                            };
                            println!(
                                "missing {file} {tag} {:?} {:?} {:?}",
                                opts,
                                small.validate_number_options(tag, &opts),
                                small.format_number(tag, &opts, 1.0)
                            );
                        }
                    }
                }
                // Datetimes on a provider without date data: the first
                // missing marker in ICU's load order (third audit, B).
                let styles = [None, Some(StyleLength::Full), Some(StyleLength::Short)];
                for tag in ["en", "ja-u-ca-japanese", "ar-u-hc-h23", "th", "fr-u-ca-islamic", "zh-u-rg-twzzzz"] {
                    for zone in [None, Some("UTC"), Some("America/New_York"), Some("Nowhere/Else")] {
                        for date_style in styles {
                            for time_style in styles {
                                let opts = DateTimeOptions {
                                    date_style,
                                    time_style,
                                    time_zone: zone.map(String::from),
                                };
                                println!(
                                    "missing-date {file} {tag} {opts:?} {:?} {:?}",
                                    small.validate_datetime_options(tag, &opts),
                                    small.format_datetime(tag, &opts, 1)
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

// Move the anchored text start state of each list DFA to every offset of
// its transitions and just past them. The catalogue's own build of
// regex-automata has no alloc feature: it checks only that a start state
// is not a match state, and a start that does not begin a state can
// panic or read other bytes when matched.
fn dfa_starts(raw: &[u8]) {
    let magic = b"rust-regex-automata-dfa-sparse";
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut from = 0;
    while let Some(k) = raw[from..].windows(magic.len()).position(|x| x == magic) {
        let at = from + k;
        from = at + 1;
        let size = u32::from_le_bytes(raw[at + 312..at + 316].try_into().unwrap());
        let entry = at + 316 + size as usize + 276 + 8 * 4;
        for id in 0..size + 3 {
            let mut blob = raw.to_vec();
            blob[entry..entry + 4].copy_from_slice(&id.to_le_bytes());
            let answer = std::panic::catch_unwind(|| {
                let mut c = IntlCatalogue::from_postcard(&blob).map_err(|e| e.to_string())?;
                let mut out = Vec::new();
                for (kind, items) in [
                    (ListKind::Conjunction, ["a", "isla"]),
                    (ListKind::Conjunction, ["a", "b"]),
                    (ListKind::Disjunction, ["a", "oso"]),
                    (ListKind::Disjunction, ["a", "b"]),
                ] {
                    out.push(format!("{:?}", c.format_list("es", kind, ListWidth::Long, &items)));
                }
                Ok::<_, String>(out.join(" "))
            });
            let text = match answer {
                Ok(Ok(t)) => t,
                Ok(Err(e)) => format!("open {e}"),
                Err(_) => "panic".into(),
            };
            println!("dfa-start {at} {id} {text}");
        }
    }
    std::panic::set_hook(hook);
}

// Zones at offset zero, fixed Etc offsets and ones with seconds, in each
// time style and a few locales: names, localized offsets and fallbacks.
fn zones(raw: &[u8]) {
    let mut c = IntlCatalogue::from_postcard(raw).unwrap();
    let styles = [None, Some(StyleLength::Full), Some(StyleLength::Long), Some(StyleLength::Medium), Some(StyleLength::Short)];
    for zone in [
        "UTC", "Etc/UTC", "Etc/GMT", "Etc/GMT+0", "Etc/GMT-0", "Etc/GMT0", "GMT", "Etc/GMT-1", "Etc/GMT-3", "Etc/GMT-12",
        "Etc/GMT-13", "Etc/GMT-14", "Etc/GMT+1", "Etc/GMT+5", "Etc/GMT+11", "Etc/GMT+12", "Africa/Abidjan",
        "Atlantic/Reykjavik", "Europe/London", "Africa/Monrovia", "Asia/Kathmandu", "Pacific/Chatham", "America/St_Johns",
        "Australia/Eucla", "Africa/Casablanca", "Antarctica/Troll",
    ] {
        for tag in ["en", "fr", "de", "ja", "ar", "hi", "ru", "zh"] {
            for time_style in styles {
                let opts = DateTimeOptions { date_style: None, time_style, time_zone: Some(zone.into()) };
                for epoch in [-2_208_988_800_000_i64, -86_400_123, 978_307_200_000, 1_719_792_000_000] {
                    println!("zone {zone} {tag} {time_style:?} {epoch} {:?}", c.format_datetime(tag, &opts, epoch));
                }
            }
        }
    }
}

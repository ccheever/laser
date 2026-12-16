use exact_js_intl_catalogue::*;
use exact_js_intl_pack::{pack_base, PackFilter};
use icu_decimal::provider::*;
use icu_experimental::dimension::provider::percent::DecimalPercentV1;
use icu_list::provider::*;
use icu_plurals::provider::*;
use icu_provider::prelude::*;
use std::fmt::Write;

fn lit(bytes: &[u8]) -> String {
    let mut s = String::from("b\"");
    for b in bytes {
        write!(s, "\\x{b:02x}").unwrap();
    }
    s.push('"');
    s
}

fn raw(cat: &IntlCatalogue, info: DataMarkerInfo, locale: &str, attr: &str) -> String {
    let data_locale = locale.parse().unwrap();
    let mut req = DataRequest::default();
    req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
        DataMarkerAttributes::try_from_str(attr).unwrap(),
        &data_locale,
    );
    let result = DynamicDataProvider::<BufferMarker>::load_data(cat.provider(), info, req).unwrap();
    lit(result.payload.get())
}

fn start(name: &str) {
    println!("\n@export_abi\npub fn test_intl_{name}() -> bool:\n\tfacets no_gc, fuel");
}
fn writer() {
    println!("\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
}
fn answer(call: String, expected: &str) {
    println!("\tif {call}!={}: return false", expected.len());
    println!(
        "\treturn dst.as_slice().eq_at(0, {})",
        lit(expected.as_bytes())
    );
}

include!("render_parts/calendars.rs");
include!("render_parts/mutated.rs");

fn main() {
    let blob = pack_base(&PackFilter {
        locales: Some(&[
            "en-US", "fr", "de", "es", "zh", "zh-Hant", "tr", "ja", "ar", "hi", "ru", "pl", "pt-PT",
        ]),
        calendars: Some(&["gregory"]),
    })
    .unwrap();
    std::fs::write("pruned.bin", &blob).unwrap();
    let mut cat = IntlCatalogue::from_postcard(&blob).unwrap();
    for (i, (l, k)) in [
        ("en", 0),
        ("ar", 0),
        ("ru", 0),
        ("pl", 0),
        ("fr", 0),
        ("en", 1),
        ("ja", 1),
    ]
    .into_iter()
    .enumerate()
    {
        start(&format!("plural_{i}"));
        let marker = [PluralsCardinalV1::INFO, PluralsOrdinalV1::INFO][k];
        println!("\tlet data: Slice[u8]={}", raw(&cat, marker, l, ""));
        for v in [
            0.,
            -1.,
            2.,
            3.,
            5.,
            11.,
            22.,
            103.,
            0.5,
            1.2,
            1e6,
            1e25,
            f64::NAN,
        ] {
            let want = cat
                .select_plural(l, [PluralKind::Cardinal, PluralKind::Ordinal][k], v)
                .unwrap();
            let cat_id = ["zero", "one", "two", "few", "many", "other"]
                .iter()
                .position(|s| *s == want)
                .unwrap();
            println!(
                "\tif intl_plural(data:, bits: {})!={cat_id}: return false",
                v.to_bits()
            );
        }
        println!("\treturn true");
    }
    for (i, (l, k, w, items)) in [
        ("en", 0, 0, vec![]),
        ("en", 0, 0, vec!["one"]),
        ("en", 0, 0, vec!["a", "b"]),
        ("en", 0, 0, vec!["", "b", "雪", "d"]),
        ("fr", 1, 1, vec!["a", "b", "c"]),
        ("zh", 2, 2, vec!["a", "b"]),
        ("es", 0, 0, vec!["uno", "isla"]),
        ("es", 0, 0, vec!["a", "hielo"]),
        ("es", 1, 0, vec!["p", "oso"]),
        ("ja", 1, 0, vec!["一", "二", "三"]),
    ]
    .into_iter()
    .enumerate()
    {
        let want = cat
            .format_list(
                l,
                [ListKind::Conjunction, ListKind::Disjunction, ListKind::Unit][k],
                [ListWidth::Long, ListWidth::Short, ListWidth::Narrow][w],
                &items,
            )
            .unwrap();
        start(&format!("list_{i}"));
        writer();
        let data = raw(
            &cat,
            [ListAndV1::INFO, ListOrV1::INFO, ListUnitV1::INFO][k],
            l,
            ["W", "S", "N"][w],
        );
        println!("\tvar ends: FixedArray[u32, 8]=fixed_new()");
        let mut n = 0;
        for (j, item) in items.iter().enumerate() {
            n += item.len();
            println!("\tends[{j}]={n}");
        }
        answer(format!("intl_list(data: {data}, text: {}, ends: ends.as_slice().take({}), edit dst: dst.as_mut_slice())",
            lit(items.concat().as_bytes()),items.len()),&want);
    }
    for (i, (l, s, nu, v, style, group)) in [
        ("en", "", "latn", 1234.5, 0, true),
        ("de", "", "latn", -1234567.5, 0, true),
        ("fr", "", "latn", 12345.6789, 0, true),
        ("es", "", "latn", 1234., 0, true),
        ("hi", "deva", "deva", 12345678.9, 0, true),
        ("ar", "arab", "arab", -12345.5, 0, true),
        ("de", "", "latn", -0.1234, 1, true),
        ("tr", "", "latn", -0.005, 1, true),
        ("en", "", "latn", 1234.5, 1, false),
        ("en", "", "latn", -0., 0, true),
        ("ar", "", "latn", f64::INFINITY, 1, true),
        ("tr", "", "latn", f64::NEG_INFINITY, 1, true),
        ("de", "", "latn", f64::NAN, 0, true),
        ("en", "", "latn", f64::NEG_INFINITY, 0, true),
    ]
    .into_iter()
    .enumerate()
    {
        let locale = if s.is_empty() {
            l.into()
        } else {
            format!("{l}-u-nu-{nu}")
        };
        let options = NumberOptions {
            style: if style == 0 {
                NumberStyle::Decimal
            } else {
                NumberStyle::Percent
            },
            use_grouping: group,
            ..Default::default()
        };
        let want = cat.format_number(&locale, &options, v).unwrap();
        start(&format!("number_{i}"));
        writer();
        let symbols = raw(&cat, DecimalSymbolsV1::INFO, l, s);
        let digits = raw(&cat, DecimalDigitsV1::INFO, "und", nu);
        let percent = raw(&cat, DecimalPercentV1::INFO, l, "");
        answer(format!("intl_number(symbols: {symbols}, digits: {digits}, percent: {percent}, bits: {}, style: {style}, grouping: {group}, minimum: 256, maximum: 256, edit buf: work.as_mut_slice(), edit dst: dst.as_mut_slice())",v.to_bits()),&want);
    }
    use icu_experimental::dimension::provider::currency::{
        essentials::CurrencyEssentialsV1, fractions::CurrencyFractionsV1,
        symbols::CurrencySymbolsV1,
    };
    use icu_experimental::relativetime::provider::DatetimeRelativeDayLongV1;
    for (i, (l, v, auto)) in [
        ("en", 2., false),
        ("en", 12345., true),
        ("en", 9., true),
        ("en", -1., false),
        ("en", 1., true),
        ("ar", 2., false),
        ("de", -2., true),
        ("fr", -0., true),
        ("ru", 5.5, false),
    ]
    .into_iter()
    .enumerate()
    {
        let numeric = if auto {
            RelativeNumeric::Auto
        } else {
            RelativeNumeric::Always
        };
        let want = cat
            .format_relative_time(l, RelativeUnit::Day, RelativeWidth::Long, numeric, v)
            .unwrap();
        let rules = raw(&cat, PluralsCardinalV1::INFO, l, "");
        let data = raw(&cat, DatetimeRelativeDayLongV1::INFO, l, "");
        let symbols = raw(&cat, DecimalSymbolsV1::INFO, l, "");
        let digits = raw(&cat, DecimalDigitsV1::INFO, "und", "latn");
        start(&format!("relative_{i}"));
        writer();
        answer(format!("intl_relative(data: {data}, rules: {rules}, symbols: {symbols}, digits: {digits}, bits: {}, auto: {auto}, edit buf: work.as_mut_slice(), edit dst: dst.as_mut_slice())",v.to_bits()),&want);
    }
    let symbols = raw(&cat, DecimalSymbolsV1::INFO, "en", "");
    let digits = raw(&cat, DecimalDigitsV1::INFO, "und", "latn");
    let percent = raw(&cat, DecimalPercentV1::INFO, "en", "");
    let rules = raw(&cat, PluralsCardinalV1::INFO, "en", "");
    let short = raw(&cat, DecimalCompactShortV1::INFO, "en", "");
    let long = raw(&cat, DecimalCompactLongV1::INFO, "en", "");
    for (i, (v, s, is_long)) in [
        (12300., 0, false),
        (1250.1, 0, false),
        (f64::INFINITY, 0, false),
        (f64::NEG_INFINITY, 1, false),
        (9274743., 0, true),
        (12., 1, true),
        (-12., 1, false),
        (0.5, 1, false),
        (999.5, 0, false),
        (0.0125, 0, false),
        (0., 0, false),
        (1250., 0, false),
        (-1350., 0, false),
        (1e12, 0, true),
    ]
    .into_iter()
    .enumerate()
    {
        let opts = NumberOptions {
            style: if s == 0 {
                NumberStyle::Decimal
            } else {
                NumberStyle::Percent
            },
            notation: if is_long {
                NumberNotation::CompactLong
            } else {
                NumberNotation::CompactShort
            },
            ..Default::default()
        };
        let want = cat.format_number("en", &opts, v).unwrap();
        let patterns = if is_long { &long } else { &short };
        start(&format!("compact_{i}"));
        writer();
        answer(format!("intl_compact(patterns: {patterns}, rules: {rules}, symbols: {symbols}, digits: {digits}, percent: {percent}, bits: {}, style: {s}, grouping: true, minimum: 256, maximum: 256, edit buf: work.as_mut_slice(), edit tmp: aux.as_mut_slice(), edit dst: dst.as_mut_slice())",v.to_bits()),&want);
    }
    for (i, v) in [1000., 1200., 2100., 1200000.].into_iter().enumerate() {
        let want = cat
            .format_number(
                "fr",
                &NumberOptions {
                    notation: NumberNotation::CompactLong,
                    ..Default::default()
                },
                v,
            )
            .unwrap();
        let symbols = raw(&cat, DecimalSymbolsV1::INFO, "fr", "");
        let patterns = raw(&cat, DecimalCompactLongV1::INFO, "fr", "");
        let rules = raw(&cat, PluralsCardinalV1::INFO, "fr", "");
        start(&format!("french_{i}"));
        writer();
        answer(format!("intl_compact(patterns: {patterns}, rules: {rules}, symbols: {symbols}, digits: {digits}, percent: {percent}, bits: {}, style: 0, grouping: true, minimum: 256, maximum: 256, edit buf: work.as_mut_slice(), edit tmp: aux.as_mut_slice(), edit dst: dst.as_mut_slice())",v.to_bits()),&want);
    }
    let fractions = raw(&cat, CurrencyFractionsV1::INFO, "und", "");
    for (i, (l, code, as_code, v, compact)) in [
        ("en", "USD", false, 0.825, false),
        ("en", "USD", false, -1200., true),
        ("en", "USD", true, 1200., true),
        ("en", "USD", false, f64::NAN, false),
        ("en", "USD", false, f64::NEG_INFINITY, false),
        ("en", "JPY", true, 1234.5, false),
        ("de", "EUR", false, 1234.56, false),
        ("de", "EUR", false, -1234.5, false),
        ("de", "EUR", false, f64::NAN, false),
        ("en", "USD", false, 1234567890123456., true),
    ]
    .into_iter()
    .enumerate()
    {
        let display = if as_code {
            CurrencyDisplay::Code
        } else {
            CurrencyDisplay::Symbol
        };
        let opts = NumberOptions {
            style: NumberStyle::Currency {
                code: code.into(),
                display,
            },
            notation: if compact {
                NumberNotation::CompactShort
            } else {
                NumberNotation::Standard
            },
            ..Default::default()
        };
        let want = cat.format_number(l, &opts, v).unwrap();
        let essentials = raw(&cat, CurrencyEssentialsV1::INFO, l, "");
        let symbol = if as_code {
            lit(&[])
        } else {
            raw(&cat, CurrencySymbolsV1::INFO, l, code)
        };
        let symbols = raw(&cat, DecimalSymbolsV1::INFO, l, "");
        let patterns = if compact { short.clone() } else { lit(&[]) };
        start(&format!("money_{i}"));
        writer();
        answer(format!("intl_currency(essentials: {essentials}, fractions: {fractions}, symbol: {symbol}, code: {}, symbols: {symbols}, digits: {digits}, compact: {patterns}, rules: {rules}, bits: {}, minimum: 256, maximum: 256, edit rendered: work.as_mut_slice(), edit sample: aux.as_mut_slice(), edit tmp: extra.as_mut_slice(), edit dst: dst.as_mut_slice())",lit(code.as_bytes()),v.to_bits()),&want);
    }
    // Reuse the real sparse payloads in a complete session. Cover the
    // dispatch boundaries in addition to the lower-level formatter calls.
    use icu_experimental::relativetime::provider::DatetimeRelativeSecondLongV1;
    let mut packed = BlobBuilder::new();
    for (m, loc, attr) in [
        (DecimalSymbolsV1::INFO, "en", ""),
        (DecimalDigitsV1::INFO, "und", "latn"),
        (DecimalCompactShortV1::INFO, "en", ""),
        (DecimalCompactLongV1::INFO, "en", ""),
        (CurrencyFractionsV1::INFO, "und", ""),
        (CurrencyEssentialsV1::INFO, "en", ""),
        (CurrencySymbolsV1::INFO, "en", "USD"),
        (PluralsCardinalV1::INFO, "en", ""),
        (DatetimeRelativeSecondLongV1::INFO, "en", ""),
    ] {
        let locale = loc.parse().unwrap();
        let mut req = DataRequest::default();
        req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
            DataMarkerAttributes::try_from_str(attr).unwrap(),
            &locale,
        );
        let r = DynamicDataProvider::<BufferMarker>::load_data(cat.provider(), m, req).unwrap();
        packed.insert_entry(m, r.metadata.checksum, loc, attr, r.payload.get().to_vec());
    }
    // The full provider registers this marker even for currencies with
    // no overrides. Its absence is a different error from a missing ID.
    packed.register_marker(icu_experimental::dimension::provider::currency::symbols::CurrencyDecimalSymbolsV1::INFO);
    start("cache_dispatch");
    println!("\tlet wire: Slice[u8]={}", lit(&packed.finish().unwrap()));
    println!("\tvar index: FixedArray[u32, 32]=fixed_new()\n\tvar scratch: FixedArray[u8, 256]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()\n\tvar ends: FixedArray[u32, 1]=fixed_new()");
    println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
    let mut fresh = IntlCatalogue::from_postcard(&blob).unwrap();
    for (tag, kind, opt, value) in [
        ("en", 0, 64, 12345.0),
        ("en", 0, 66, 0.825),
        ("en", 0, 98, 123.0),
        ("en-u-nu-latn", 0, 68, 12345.0),
        ("en", 4, 24, 0.0),
        ("en", 4, 24, f64::INFINITY),
        ("en", 0, 68, 12345.0),
        ("en", 0, 70, 12345.0),
        ("en", 0, 72, 12345.0),
        ("en", 0, 64, f64::NEG_INFINITY),
    ] {
        let want = if kind == 4 {
            fresh.format_relative_time(
                tag,
                RelativeUnit::Second,
                RelativeWidth::Long,
                RelativeNumeric::Auto,
                value,
            )
        } else {
            let style = if opt & 3 == 2 {
                NumberStyle::Currency {
                    code: "usd".into(),
                    display: if opt == 98 {
                        CurrencyDisplay::Code
                    } else {
                        CurrencyDisplay::Symbol
                    },
                }
            } else {
                NumberStyle::Decimal
            };
            let notation = if opt & 8 != 0 {
                NumberNotation::CompactLong
            } else if opt & 4 != 0 {
                NumberNotation::CompactShort
            } else {
                NumberNotation::Standard
            };
            fresh.format_number(
                tag,
                &NumberOptions {
                    style,
                    notation,
                    ..Default::default()
                },
                value,
            )
        };
        let n = match &want {
            Ok(t) => i64::try_from(t.len()).unwrap(),
            Err(msg) if msg.starts_with("invalid decimal") => -9,
            Err(msg) => panic!("{msg}"),
        };
        println!("\tif intl_call(src: wire, index: index.as_slice(), tag: {}, category: {kind}, options: {opt}, code: b\"usd\", bits: {}, minimum: 256, maximum: 256, text: b\"\", ends: ends.as_slice().take(0), edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={n}: return false",lit(tag.as_bytes()),value.to_bits());
        if let Ok(want) = want {
            println!(
                "\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false",
                lit(want.as_bytes())
            );
        }
        println!("\tif state[0]!={}: return false", fresh.formatter_builds());
    }
    println!("\treturn true");
    // ICU's locale preferences take a missing region from -u-sd; the
    // catalogue applies that to date formatting only. The first pair
    // whose separators differ shows which data the number call used.
    {
        let mut fresh = IntlCatalogue::from_postcard(&blob).unwrap();
        let (lang, full, sd) = [("de", "de-CH", "chzh"), ("pt", "pt-PT", "pt11"), ("es", "es-MX", "mxcmx"), ("fr", "fr-CH", "chge")]
            .into_iter()
            .find(|(a, b, _)| fresh.format_number(a, &NumberOptions::default(), 12345.5).unwrap() != fresh.format_number(b, &NumberOptions::default(), 12345.5).unwrap())
            .unwrap();
        let mut packed = BlobBuilder::new();
        for (m, loc, attr) in [
            (DecimalSymbolsV1::INFO, lang, ""),
            (DecimalSymbolsV1::INFO, full, ""),
            (DecimalDigitsV1::INFO, "und", "latn"),
        ] {
            let locale = loc.parse().unwrap();
            let mut req = DataRequest::default();
            req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::try_from_str(attr).unwrap(),
                &locale,
            );
            let r = DynamicDataProvider::<BufferMarker>::load_data(cat.provider(), m, req).unwrap();
            packed.insert_entry(m, r.metadata.checksum, loc, attr, r.payload.get().to_vec());
        }
        start("cache_subdivision");
        println!("\tlet wire: Slice[u8]={}", lit(&packed.finish().unwrap()));
        println!("\tvar index: FixedArray[u32, 32]=fixed_new()\n\tvar scratch: FixedArray[u8, 256]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()\n\tvar ends: FixedArray[u32, 1]=fixed_new()");
        println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
        for tag in [format!("{lang}-u-sd-{sd}"), full.to_string(), lang.to_string()] {
            let tag = tag.as_str();
            let want = fresh.format_number(tag, &NumberOptions::default(), 12345.5).unwrap();
            println!("\tif intl_call(src: wire, index: index.as_slice(), tag: {}, category: 0, options: 64, code: b\"\", bits: {}, minimum: 256, maximum: 256, text: b\"\", ends: ends.as_slice().take(0), edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={}: return false", lit(tag.as_bytes()), f64::to_bits(12345.5), want.len());
            println!("\tif not dst.as_slice().eq_at(0, {}): return false", lit(want.as_bytes()));
        }
        println!("\treturn true");
    }
    // Date formatting takes a missing region from -u-sd and keeps an
    // explicit one. The first language whose regional short date differs
    // shows which data each tag used.
    {
        use icu_datetime::provider::semantic_skeletons::DatetimePatternsDateGregorianV1;
        let short = DateTimeOptions { date_style: Some(StyleLength::Short), ..Default::default() };
        let load = |m: DataMarkerInfo, loc: &str, attr: &str| {
            let locale = loc.parse().unwrap();
            let mut req = DataRequest::default();
            req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::try_from_str(attr).unwrap(),
                &locale,
            );
            DynamicDataProvider::<BufferMarker>::load_data(cat.provider(), m, req).ok()
                .map(|r| (r.metadata.checksum, r.payload.get().to_vec()))
        };
        let mut judge = IntlCatalogue::from_postcard(&blob).unwrap();
        let (lang, full, sd) = [("en", "en-GB", "gbsct"), ("pt", "pt-PT", "pt11"), ("es", "es-MX", "mxcmx"), ("fr", "fr-CA", "caqc"), ("de", "de-CH", "chzh")]
            .into_iter()
            .find(|(a, b, _)| load(DatetimePatternsDateGregorianV1::INFO, b, "ym0d").is_some()
                && judge.format_datetime(a, &short, 1704153600000).unwrap() != judge.format_datetime(b, &short, 1704153600000).unwrap())
            .unwrap();
        eprintln!("date subdivision pair {lang} {full}");
        let mut packed = BlobBuilder::new();
        for (m, loc, attr) in [
            (DecimalSymbolsV1::INFO, lang, ""),
            (DecimalSymbolsV1::INFO, full, ""),
            (DecimalDigitsV1::INFO, "und", "latn"),
            (DatetimePatternsDateGregorianV1::INFO, lang, "ym0d"),
            (DatetimePatternsDateGregorianV1::INFO, full, "ym0d"),
            (icu_datetime::provider::names::DatetimeNamesMonthGregorianV1::INFO, "und", "1"),
            (icu_datetime::provider::names::DatetimeNamesYearGregorianV1::INFO, lang, "3"),
            (icu_datetime::provider::names::DatetimeNamesYearGregorianV1::INFO, full, "3"),
            (icu_calendar::provider::CalendarPreferredV1::INFO, "und", ""),
        ] {
            if let Some((sum, bytes)) = load(m, loc, attr) {
                packed.insert_entry(m, sum, loc, attr, bytes);
            }
        }
        // Both read one wire: these entries and every singleton of the
        // full blob (fallback tables, IANA, case map), as a real blob has.
        let mut w = Wire::parse(&packed.finish().unwrap());
        let whole = Wire::parse(&blob);
        for (hash, sum, single, entries) in &whole.markers {
            if !*single {
                continue;
            }
            let (l, a, at) = entries[0].clone();
            w.payloads.push(whole.payloads[at].clone());
            let i = w.payloads.len() - 1;
            assert!(w.markers.iter().all(|x| x.0 != *hash));
            w.markers.push((*hash, *sum, true, vec![(l, a, i)]));
        }
        // Keep the blob's marker order (by the hash as a u32).
        let key = |h: &[u8; 4]| u32::from_le_bytes(*h);
        let order = if whole.markers.windows(2).all(|x| key(&x[0].0) < key(&x[1].0)) {
            |h: &[u8; 4]| u64::from(u32::from_le_bytes(*h))
        } else {
            assert!(whole.markers.windows(2).all(|x| x[0].0 < x[1].0));
            |h: &[u8; 4]| u64::from(u32::from_be_bytes(*h))
        };
        w.markers.sort_by_key(|x| order(&x.0));
        let input = w.encode();
        let mut fresh = IntlCatalogue::from_postcard(&input).unwrap();
        let _ = &mut judge;
        let utc = std::fs::read("utc.bin").unwrap();
        start("date_subdivision");
        println!("\tlet wire: Slice[u8]={}", lit(&input));
        println!("\tlet db: Slice[u8]={}", lit(&utc));
        println!("\tvar index: FixedArray[u32, 256]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
        println!("\tlet need=intl_decode(src: wire, edit index: index.as_mut_slice())\n\tif need<0 or need>256: return false");
        let region = &full[full.len() - 2..];
        let other = if region == "GB" { "usca" } else { "gbsct" };
        let mut seen = Vec::new();
        for tag in [format!("{lang}-u-sd-{sd}"), format!("{full}-u-sd-{other}"), format!("{lang}-{}-u-sd-{sd}", if region == "GB" { "US" } else { "GB" }), full.to_string(), lang.to_string()] {
            let want = fresh.format_datetime(&tag, &short, 1704153600000).unwrap();
            assert_eq!(want, judge.format_datetime(&tag, &short, 1704153600000).unwrap());
            seen.push(want.clone());
            println!("\tif intl_datetime(src: wire, index: index.as_slice(), tag: {}, date: 4, time: 0, zoned: false, zone: b\"\", db:, epoch: 1704153600000, validate: false, edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={}: return false", lit(tag.as_bytes()), want.len());
            println!("\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false", lit(want.as_bytes()));
        }
        eprintln!("date subdivision {seen:?}");
        println!("\treturn true");
    }
    use icu_casemap::provider::CaseMapV1;
    use icu_time::provider::iana::TimezoneIdentifiersIanaCoreV1;
    // Supply a valid Roman year override on the English medium pattern.
    // This field encoding is absent from the default ten-locale sample.
    let mut roman = blob.clone();
    let field = b"\x80\x20\x03\0\0 \x80\x40\x01\0\0,\0\0 \x80\x10\x01";
    let pos = roman.windows(field.len()).position(|v| v == field).unwrap();
    roman[pos + field.len() - 1] = 20;
    let mut styled = IntlCatalogue::from_postcard(&roman).unwrap();
    start("calendar_roman");
    writer();
    for (year, epoch) in [
        (1970, 0),
        (2024, 1704067200000),
        (4000, 64060588800000),
        (5000, 95617584000000),
    ] {
        let output = styled
            .format_datetime("en", &DateTimeOptions::default(), epoch)
            .unwrap();
        let text = output.strip_prefix("Jan 1, ").unwrap();
        if year == 1970 {
            assert_eq!(text, "mcmlxx");
        }
        println!("\tif true:\n\t\tvar w=IntlCursor(at: 0, err: 0)");
        println!("\t\tif not intl_numeric_override(value: {year}, code: 20, edit dst: dst.as_mut_slice(), edit w:): return false");
        println!(
            "\t\tif w.at!={} or not dst.as_slice().eq_at(0, {}): return false",
            text.len(),
            lit(text.as_bytes())
        );
    }
    println!("\treturn true");
    // The Hanidays override on the day of month, through day 31.
    let mut hani = blob.clone();
    hani[pos + 8] = 18;
    let mut styled = IntlCatalogue::from_postcard(&hani).unwrap();
    start("calendar_hanidays");
    writer();
    for day in [1i64, 10, 20, 21, 30, 31] {
        let output = styled
            .format_datetime("en", &DateTimeOptions::default(), 1704067200000 + (day - 1) * 86400000)
            .unwrap();
        let text = output.strip_prefix("Jan ").unwrap().strip_suffix(", 2024").unwrap();
        println!("\tif true:\n\t\tvar w=IntlCursor(at: 0, err: 0)");
        println!("\t\tif not intl_numeric_override(value: {day}, code: 18, edit dst: dst.as_mut_slice(), edit w:): return false");
        println!(
            "\t\tif w.at!={} or not dst.as_slice().eq_at(0, {}): return false",
            text.len(),
            lit(text.as_bytes())
        );
    }
    println!("\treturn true");
    let mut unchecked = BlobBuilder::new();
    let mut opening = BlobBuilder::new();
    let mut broken = BlobBuilder::new();
    // A list whose start joiner places its element past the joiner's
    // text decodes as Postcard but fails ICU's joiner validation, which
    // K checks by formatting an empty list before publishing the row.
    let mut joiner = BlobBuilder::new();
    let mut joiner_k = BlobBuilder::new();
    {
        let locale = "en".parse().unwrap();
        let mut req = DataRequest::default();
        req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(DataMarkerAttributes::try_from_str("W").unwrap(), &locale);
        let r = DynamicDataProvider::<BufferMarker>::load_data(cat.provider(), ListAndV1::INFO, req).unwrap();
        let mut p = r.payload.get().to_vec();
        assert!(p[0] < 128 && usize::from(p[0]) + 1 < p.len());
        let n = usize::from(p[0]);
        p[n + 1] = p[0] + 1;
        for b in [&mut joiner, &mut joiner_k] {
            b.insert_entry(ListAndV1::INFO, None, "en", "W", p.clone());
        }
    }
    for m in [CaseMapV1::INFO, TimezoneIdentifiersIanaCoreV1::INFO] {
        let r = DynamicDataProvider::<BufferMarker>::load_data(
            cat.provider(),
            m,
            DataRequest::default(),
        )
        .unwrap();
        broken.insert_entry(m, r.metadata.checksum, "", "", r.payload.get().to_vec());
        joiner.insert_entry(m, r.metadata.checksum, "", "", r.payload.get().to_vec());
        opening.insert_entry(m, r.metadata.checksum, "", "", r.payload.get().to_vec());
        unchecked.insert_entry(m, None, "", "", r.payload.get().to_vec());
    }
    // Rust needs the singleton data to open the catalogue. The K replay
    // exercises the plan builder directly with just the damaged markers.
    let mut damaged = BlobBuilder::new();
    for (m, attr) in [(PluralsCardinalV1::INFO, ""), (ListAndV1::INFO, "W")] {
        for b in [&mut broken, &mut damaged] {
            b.insert_entry(m, None, "en", attr, vec![255]);
        }
    }
    let mut bad = IntlCatalogue::from_postcard(&broken.finish().unwrap()).unwrap();
    let empty = BlobBuilder::new().finish().unwrap();
    let missing = IntlCatalogue::from_postcard(&empty).err().unwrap();
    assert!(missing.contains("IanaParser") && missing.contains("Missing data for marker"));
    start("cache_corrupt");
    println!("\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 16]=fixed_new()\n\tvar scratch: FixedArray[u8, 16]=fixed_new()\n\tvar index: FixedArray[u32, 16]=fixed_new()");
    println!("\tlet empty: Slice[u8]={}", lit(&empty));
    println!("\tif intl_decode(src: empty, edit index: index.as_mut_slice())<0: return false");
    println!("\tif intl_open(src: empty, index: index.as_slice(), edit state: state.as_mut_slice())!=4: return false");
    println!("\tlet wire: Slice[u8]={}", lit(&damaged.finish().unwrap()));
    println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
    for (category, marker) in [(2, PluralsCardinalV1::INFO), (3, ListAndV1::INFO)] {
        let err = if category == 2 {
            bad.validate_plural_options("en", PluralKind::Cardinal)
        } else {
            bad.validate_list_options("en", ListKind::Conjunction, ListWidth::Long)
        }
        .unwrap_err();
        assert!(err.contains("Deserialize"));
        let result = -4294967296_i64 - i64::from(u32::from_be_bytes(marker.id.hashed().to_bytes()));
        println!("\tif intl_ensure(src: wire, index: index.as_slice(), tag: b\"en\", category: {category}, options: 0, code: b\"\", edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice())!={result}: return false");
        println!(
            "\tif state[0]!={} or state[3]!={} or state[4]!={}: return false",
            bad.formatter_builds(),
            bad.cache_len().2,
            bad.cache_len().3
        );
    }
    println!("\treturn true");
    let mut bad = IntlCatalogue::from_postcard(&joiner.finish().unwrap()).unwrap();
    let err = bad.validate_list_options("en", ListKind::Conjunction, ListWidth::Long).unwrap_err();
    eprintln!("list joiner index: {err}");
    let result = -4294967296_i64 - i64::from(u32::from_be_bytes(ListAndV1::INFO.id.hashed().to_bytes()));
    start("cache_list_joiner");
    println!("\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 16]=fixed_new()\n\tvar scratch: FixedArray[u8, 16]=fixed_new()\n\tvar index: FixedArray[u32, 16]=fixed_new()");
    println!("\tlet wire: Slice[u8]={}", lit(&joiner_k.finish().unwrap()));
    println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
    assert!(err.contains("Deserialize"), "{err}");
    println!("\tif intl_ensure(src: wire, index: index.as_slice(), tag: b\"en\", category: 3, options: 0, code: b\"\", edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice())!={result}: return false");
    println!("\treturn state[0]=={} and state[3]=={} and state[4]=={}", bad.formatter_builds(), bad.cache_len().2, bad.cache_len().3);
    let raw_case = opening.finish().unwrap();
    let absent = unchecked.finish().unwrap();
    let missing = IntlCatalogue::from_postcard(&absent).err().unwrap();
    assert!(missing.ends_with("Missing checksum"));
    std::fs::write("absent.bin", &absent).unwrap();
    std::fs::write("minimal.bin", &raw_case).unwrap();
    let mut mapped = IntlCatalogue::from_postcard(&raw_case).unwrap();
    start("cache_iana");
    println!("\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar index: FixedArray[u32, 16]=fixed_new()\n\tvar scratch: FixedArray[u8, 16]=fixed_new()\n\tvar keys: FixedArray[u8, 16]=fixed_new()");
    println!("\tlet absent: Slice[u8]={}",lit(&absent));
    println!("\tif intl_decode(src: absent, edit index: index.as_mut_slice())<0: return false");
    println!("\tif intl_open(src: absent, index: index.as_slice(), edit state: state.as_mut_slice())!=6 or state[5127]!=0: return false");
    println!("\tlet minimal: Slice[u8]={}",lit(&raw_case));
    println!("\tif intl_decode(src: minimal, edit index: index.as_mut_slice())<0: return false");
    println!("\tif intl_open(src: minimal, index: index.as_slice(), edit state: state.as_mut_slice())!=0: return false");
    for (style, options) in [(NumberStyle::Decimal,0),(NumberStyle::Currency{code:"usd".into(),display:CurrencyDisplay::Symbol},2)] {
        let err=mapped.validate_number_options("en-us-x-foo",&NumberOptions{style,..Default::default()}).unwrap_err();
        let bytes:Vec<u8>=err.split("hash: [").nth(1).unwrap().split(']').next().unwrap().split(", ").map(|s|s.parse().unwrap()).collect();
        let id=u32::from_be_bytes(bytes[4..].try_into().unwrap());
        let status= -8589934592_i64-i64::from(id);
        println!("\tif intl_ensure(src: minimal, index: index.as_slice(), tag: b\"en-us-x-foo\", category: 0, options: {options}, code: b\"usd\", edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice())!={status}: return false");
    }
    println!("\treturn state[0]==0");

    start("case");
    println!("\tlet wire: Slice[u8]={}", lit(&raw_case));
    println!("\tvar index: FixedArray[u32, 8]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()");
    println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
    println!("\tif intl_open(src: wire, index: index.as_slice(), edit state: state.as_mut_slice())!=0: return false");
    println!("\tlet data=wire.tail(as_u32(state[5127])).take(as_u32(state[5127]>>32))");
    writer();
    for (l, t, upper) in [
        ("tr", "istanbul", true),
        ("tr", "Iİ", false),
        ("az", "i", true),
        ("en-US", "Straße", true),
        ("el", "ΟΣ", false),
        ("en", "İ", false),
        ("lt", "I\u{301} J\u{300} Į\u{308} ÌÍĨ", false),
        ("lt", "i\u{307}", true),
        ("hy", "և", true),
        ("en", "ﬃ 𐐀𐐷", true),
        ("tr", "I\u{328}\u{307}", false),
        ("el", "ι υ ί υ Ϊ Ϋ α\u{301}ι α\u{301}υ Ω\u{345}ι", true),
        ("el", "άι όυ α\u{301}ι αι αυ ι\u{308}", true),
        ("el", "Μάιος ή Ή και άυλος ῳ", true),
        // Both ends of the two Greek data ranges.
        ("el", "\u{370}\u{301} \u{3ff}\u{301} \u{1f00} \u{1ffc}\u{301} \u{36f}\u{301} \u{400}\u{301} \u{1eff}\u{301} \u{1ffd}\u{301}", true),
    ] {
        let want = if upper {
            mapped.to_locale_upper_case(l, t)
        } else {
            mapped.to_locale_lower_case(l, t)
        }
        .unwrap();
        println!("\tif intl_case(data:, locale: {}, text: {}, upper: {upper}, edit scratch: scratch.as_mut_slice(), edit dst: dst.as_mut_slice())!={}: return false",lit(l.as_bytes()),lit(t.as_bytes()),want.len());
        println!(
            "\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false",
            lit(want.as_bytes())
        );
        // Every shorter destination asks the host to grow it.
        println!("\tfor k in 0..<{}:\n\t\tif intl_case(data:, locale: {}, text: {}, upper: {upper}, edit scratch: scratch.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(k))!= -1: return false", want.len(), lit(l.as_bytes()), lit(t.as_bytes()));
    }
    println!("\treturn true");
    // Exercise the public date entry on real patterns, names, UTC offsets
    // and a projection of the same transition data as the Rust oracle.
    use icu_datetime::provider::{names::*, semantic_skeletons::*, time_zones::*};
    use icu_time::provider::TimezonePeriodsV1;
    let mut packed = BlobBuilder::new();
    for (m, attr) in [
        (DecimalSymbolsV1::INFO, ""),
        (DecimalDigitsV1::INFO, "latn"),
        (DatetimePatternsDateGregorianV1::INFO, "ym0d"),
        (DatetimePatternsDateGregorianV1::INFO, "ym0de"),
        (DatetimeNamesWeekdayV1::INFO, "5"),
        (DatetimeNamesMonthGregorianV1::INFO, "5"),
        (DatetimeNamesMonthGregorianV1::INFO, "3"),
        // A numeric month loads the root's numeric month names.
        (DatetimeNamesMonthGregorianV1::INFO, "1"),
        (DatetimeNamesYearGregorianV1::INFO, "3"),
        (DatetimeNamesDayperiodV1::INFO, "3"),
        (DatetimePatternsTimeV1::INFO, "j"),
        (DatetimePatternsGlueV1::INFO, "mdtz"),
        (DatetimePatternsGlueV1::INFO, "mtz"),
        (DatetimePatternsGlueV1::INFO, "ldt"),
        (TimezoneNamesEssentialsV1::INFO, ""),
        (TimezoneNamesSpecificShortV1::INFO, ""),
        (TimezoneIdentifiersIanaCoreV1::INFO, ""),
        (TimezonePeriodsV1::INFO, ""),
        // An unset calendar loads the region's preference, as ICU does.
        (icu_calendar::provider::CalendarPreferredV1::INFO, ""),
    ] {
        let preferred = m == icu_calendar::provider::CalendarPreferredV1::INFO
            || (m == DatetimeNamesMonthGregorianV1::INFO && attr == "1");
        let loc = if m.is_singleton {
            DataLocale::default()
        } else if preferred {
            "und".parse().unwrap()
        } else {
            "en".parse().unwrap()
        };
        let mut req = DataRequest::default();
        req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
            DataMarkerAttributes::try_from_str(attr).unwrap(),
            &loc,
        );
        let r = DynamicDataProvider::<BufferMarker>::load_data(cat.provider(), m, req).unwrap();
        let tag = if m == DecimalDigitsV1::INFO || preferred {
            "und"
        } else {
            "en"
        };
        packed.insert_entry(m, r.metadata.checksum, tag, attr, r.payload.get().to_vec());
    }
    let wire = packed.finish().unwrap();
    start("dates");
    println!("\tlet wire: Slice[u8]={}", lit(&wire));
    println!(
        "\tlet db: Slice[u8]={}",
        lit(&std::fs::read("tiny.bin").unwrap())
    );
    println!("\tvar index: FixedArray[u32, 64]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
    println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
    use StyleLength::*;
    let mut fresh = IntlCatalogue::from_postcard(&blob).unwrap();
    for (d, t, z, ms) in [
        (Some(Medium), None, Some("Missing"), i64::MAX),
        (Some(Medium), None, None, -8334601228800001),
        (Some(Medium), None, None, -8334601228800000),
        (Some(Medium), None, None, 8210266876799999),
        (Some(Medium), None, None, 8210266876800000),
        (Some(Medium), None, None, -377705116800001),
        (Some(Medium), None, None, 253402300800000),
        (Some(Medium), None, Some("Asia/Kolkata"), 253402300799999),
        (Some(Medium), None, None, -377705116800000),
        (Some(Medium), None, None, 253402300799999),
        (Some(Medium), None, Some("America/Los_Angeles"), 253402300800000),
        (Some(Full), None, None, -1),
        (Some(Short), None, None, 0),
        (Some(Short), None, None, 4102444800000),
        (None, None, None, 1583020799123),
        (None, Some(Short), None, -1),
        (Some(Long), Some(Full), None, 0),
        (None, Some(Medium), Some("UTC"), 0),
        (
            Some(Medium),
            Some(Short),
            Some("America/Los_Angeles"),
            1710064799999,
        ),
        (
            Some(Medium),
            Some(Short),
            Some("America/Los_Angeles"),
            1710064800000,
        ),
        (
            Some(Medium),
            Some(Short),
            Some("America/Los_Angeles"),
            1730624400000,
        ),
        (Some(Medium), Some(Short), Some("Asia/Kolkata"), -1),
        (Some(Long), None, Some("Missing"), 1),
        (Some(Long), None, None, i64::MAX),
    ] {
        let opts = DateTimeOptions {
            date_style: d,
            time_style: t,
            time_zone: z.map(String::from),
        };
        let expected = fresh.format_datetime("en", &opts, ms);
        let status = match &expected {
            Ok(s) => i64::try_from(s.len()).unwrap(),
            Err(s) if s.starts_with("unknown IANA") => -6,
            Err(s) if s.starts_with("timestamp out of range") => -7,
            Err(s) if s.starts_with("invalid calendar date: The year = ") => {
                let year = s.strip_prefix("invalid calendar date: The year = ").unwrap()
                    .strip_suffix(" argument is out of range -9999..=9999").unwrap();
                -1000000 - year.parse::<i64>().unwrap()
            }
            Err(s) => panic!("{s}"),
        };
        println!("\tif intl_datetime(src: wire, index: index.as_slice(), tag: b\"en\", date: {}, time: {}, zoned: {}, zone: {}, db:, epoch: {ms}, validate: false, edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={status}: return false",d.map_or(0,|x|x as u32+1),t.map_or(0,|x|x as u32+1),z.is_some(),lit(z.unwrap_or("").as_bytes()));
        if let Ok(want) = expected {
            println!(
                "\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false",
                lit(want.as_bytes())
            );
        }
        println!(
            "\tif state[0]!={} or state[2]!={}: return false",
            fresh.formatter_builds(),
            fresh.cache_len().1
        );
    }
    println!("\treturn true");
    // Fixed Etc zones, zero and fractional-hour offsets through the same
    // English wire: localized offsets and the Etc/GMT id checks.
    start("dates_zones");
    println!("\tlet wire: Slice[u8]={}", lit(&wire));
    println!("\tlet db: Slice[u8]={}", lit(&std::fs::read("zones.bin").unwrap()));
    println!("\tvar index: FixedArray[u32, 64]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
    println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
    for zone in ["Europe/London", "Etc/GMT", "Etc/GMT-1", "Etc/GMT-3", "Etc/GMT-14", "Etc/GMT+1", "Etc/GMT+5", "Etc/GMT+12", "Asia/Kathmandu"] {
        // The wire packs the Long and Full time patterns.
        for t in [Long, Full] {
            for ms in [978307200000_i64, 1719792000000] {
                let opts = DateTimeOptions { date_style: None, time_style: Some(t), time_zone: Some(zone.into()) };
                let want = fresh.format_datetime("en", &opts, ms).unwrap();
                println!("\tif intl_datetime(src: wire, index: index.as_slice(), tag: b\"en\", date: 0, time: {}, zoned: true, zone: {}, db:, epoch: {ms}, validate: false, edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={}: return false", t as u32 + 1, lit(zone.as_bytes()), want.len());
                println!("\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false", lit(want.as_bytes()));
            }
        }
    }
    println!("\treturn true");
    calendars();
    plural_digits();
    locales();
    // Give Pilot a small independent blob of real root payloads. Query
    // Rust's full provider for the formatter results and eviction trace.
    let mut small = BlobBuilder::new();
    for (m, attr) in [
        (DecimalSymbolsV1::INFO, ""),
        (DecimalDigitsV1::INFO, "latn"),
        (PluralsCardinalV1::INFO, ""),
        (ListAndV1::INFO, "W"),
        (DatetimeRelativeDayLongV1::INFO, ""),
    ] {
        let loc = DataLocale::default();
        let mut req = DataRequest::default();
        req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
            DataMarkerAttributes::try_from_str(attr).unwrap(),
            &loc,
        );
        let r = DynamicDataProvider::<BufferMarker>::load_data(cat.provider(), m, req).unwrap();
        small.insert_entry(
            m,
            r.metadata.checksum,
            "und",
            attr,
            r.payload.get().to_vec(),
        );
    }
    let wire = small.finish().unwrap();
    start("cache");
    println!("\tlet wire: Slice[u8]={}", lit(&wire));
    println!("\tvar index: FixedArray[u32, 32]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 1024]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 50]=fixed_new()\n\tvar ends: FixedArray[u32, 2]=fixed_new()\n\tends[0]=1\n\tends[1]=2");
    println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
    let mut fresh = IntlCatalogue::from_postcard(&blob).unwrap();
    for (kind, opt) in [(0, 64), (2, 0), (3, 0), (4, 9)] {
        let v = 2.;
        let want = match kind {
            0 => fresh
                .format_number("und", &NumberOptions::default(), v)
                .unwrap(),
            2 => fresh
                .select_plural("und", PluralKind::Cardinal, v)
                .unwrap()
                .to_string(),
            3 => fresh
                .format_list("und", ListKind::Conjunction, ListWidth::Long, &["a", "b"])
                .unwrap(),
            _ => fresh
                .format_relative_time(
                    "und",
                    RelativeUnit::Day,
                    RelativeWidth::Long,
                    RelativeNumeric::Always,
                    v,
                )
                .unwrap(),
        };
        let result = if kind == 2 {
            ["zero", "one", "two", "few", "many", "other"]
                .iter()
                .position(|s| *s == want)
                .unwrap()
        } else {
            want.len()
        };
        println!("\tif intl_call(src: wire, index: index.as_slice(), tag: b\"und\", category: {kind}, options: {opt}, code: b\"\", bits: {}, minimum: 256, maximum: 256, text: b\"ab\", ends: ends.as_slice(), edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={result}: return false",v.to_bits());
        if kind != 2 {
            println!(
                "\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false",
                lit(want.as_bytes())
            );
        }
        println!(
            "\tif state[0]!={} or state[{}]!=1: return false",
            fresh.formatter_builds(),
            kind + 1
        );
    }
    let mut tags = vec![
        "uNd-x-test".to_string(),
        "bad locale!".into(),
        "en-us".into(),
        "en-US-t-es".into(),
        "en-US-u-nu-latn".into(),
    ];
    for i in 0..66 {
        tags.push(format!("en-{:03}", i));
    }
    tags.extend([
        "en-003".into(),
        "en-066".into(),
        "en-002".into(),
        "en-003".into(),
    ]);
    for tag in tags {
        let ok = fresh
            .validate_number_options(&tag, &NumberOptions::default())
            .is_ok();
        println!("\tif (intl_ensure(src: wire, index: index.as_slice(), tag: {}, category: 0, options: 64, code: b\"\", edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice())>0)!={ok}: return false",lit(tag.as_bytes()));
        println!(
            "\tif state[0]!={} or state[1]!={}: return false",
            fresh.formatter_builds(),
            fresh.cache_len().0
        );
    }
    println!("\treturn true");
    mutated(&blob);
}

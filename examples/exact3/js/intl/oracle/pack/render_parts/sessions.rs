// Whole sessions through intl_call and intl_datetime on packed wires:
// the number and relative dispatch, and the -u-sd subdivision rules for
// numbers and dates. Included by render.rs.
fn sessions(blob: &[u8], cat: &mut IntlCatalogue) {
    use icu_experimental::dimension::provider::currency::{
        essentials::CurrencyEssentialsV1, fractions::CurrencyFractionsV1,
        symbols::CurrencySymbolsV1,
    };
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
}

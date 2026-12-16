// A small independent blob of root payloads: formatter results, the
// eviction trace and tag validation through intl_ensure. Included by
// render.rs.
fn small_cache(blob: &[u8], cat: &mut IntlCatalogue) {
    use icu_experimental::relativetime::provider::DatetimeRelativeDayLongV1;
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
}

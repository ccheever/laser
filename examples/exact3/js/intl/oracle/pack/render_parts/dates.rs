// The public date entry on an English wire of real patterns, names,
// offsets and transition data, through ranges, styles and fixed zones.
// Included by render.rs.
fn dates(blob: &[u8], cat: &mut IntlCatalogue) {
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
}

// Calendar, era and month-name vectors. Included by render.rs.
fn calendars() {
    use icu_calendar::provider::CalendarJapaneseModernV1;
    use icu_datetime::provider::{names::*, semantic_skeletons::*};
    let blob = pack_base(&PackFilter {
        locales: Some(&["en", "zh", "fr", "ja", "he", "th", "fa", "hi", "ko", "ar"]),
        calendars: None,
    })
    .unwrap();
    std::fs::write("calendars.bin", &blob).unwrap();
    let mut cat = IntlCatalogue::from_postcard(&blob).unwrap();
    let utc = std::fs::read("utc.bin").unwrap();
    let mut hebrew_wire = Vec::new();
    let mut japanese_wire = Vec::new();
    let mut chinese_wire = Vec::new();
    for (i, (tag, d, m, y)) in [
        (
            "en-u-ca-buddhist",
            DatetimePatternsDateBuddhistV1::INFO,
            DatetimeNamesMonthBuddhistV1::INFO,
            DatetimeNamesYearBuddhistV1::INFO,
        ),
        (
            "zh-u-ca-chinese",
            DatetimePatternsDateChineseV1::INFO,
            DatetimeNamesMonthChineseV1::INFO,
            DatetimeNamesYearChineseV1::INFO,
        ),
        (
            "en-u-ca-coptic",
            DatetimePatternsDateCopticV1::INFO,
            DatetimeNamesMonthCopticV1::INFO,
            DatetimeNamesYearCopticV1::INFO,
        ),
        (
            "ja-u-ca-dangi",
            DatetimePatternsDateDangiV1::INFO,
            DatetimeNamesMonthDangiV1::INFO,
            DatetimeNamesYearDangiV1::INFO,
        ),
        (
            "en-u-ca-ethioaa",
            DatetimePatternsDateEthiopianV1::INFO,
            DatetimeNamesMonthEthiopianV1::INFO,
            DatetimeNamesYearEthiopianV1::INFO,
        ),
        (
            "en-u-ca-ethiopic",
            DatetimePatternsDateEthiopianV1::INFO,
            DatetimeNamesMonthEthiopianV1::INFO,
            DatetimeNamesYearEthiopianV1::INFO,
        ),
        (
            "he-u-ca-hebrew",
            DatetimePatternsDateHebrewV1::INFO,
            DatetimeNamesMonthHebrewV1::INFO,
            DatetimeNamesYearHebrewV1::INFO,
        ),
        (
            "en-u-ca-indian",
            DatetimePatternsDateIndianV1::INFO,
            DatetimeNamesMonthIndianV1::INFO,
            DatetimeNamesYearIndianV1::INFO,
        ),
        (
            "en-u-ca-islamic",
            DatetimePatternsDateHijriV1::INFO,
            DatetimeNamesMonthHijriV1::INFO,
            DatetimeNamesYearHijriV1::INFO,
        ),
        (
            "en-u-ca-islamic-civil",
            DatetimePatternsDateHijriV1::INFO,
            DatetimeNamesMonthHijriV1::INFO,
            DatetimeNamesYearHijriV1::INFO,
        ),
        (
            "en-u-ca-islamic-tbla",
            DatetimePatternsDateHijriV1::INFO,
            DatetimeNamesMonthHijriV1::INFO,
            DatetimeNamesYearHijriV1::INFO,
        ),
        (
            "en-u-ca-islamic-umalqura",
            DatetimePatternsDateHijriV1::INFO,
            DatetimeNamesMonthHijriV1::INFO,
            DatetimeNamesYearHijriV1::INFO,
        ),
        (
            "ja-u-ca-japanese",
            DatetimePatternsDateJapaneseV1::INFO,
            DatetimeNamesMonthJapaneseV1::INFO,
            DatetimeNamesYearJapaneseV1::INFO,
        ),
        (
            "en-u-ca-persian",
            DatetimePatternsDatePersianV1::INFO,
            DatetimeNamesMonthPersianV1::INFO,
            DatetimeNamesYearPersianV1::INFO,
        ),
        (
            "en-u-ca-roc",
            DatetimePatternsDateRocV1::INFO,
            DatetimeNamesMonthRocV1::INFO,
            DatetimeNamesYearRocV1::INFO,
        ),
        (
            "ko-u-ca-dangi",
            DatetimePatternsDateDangiV1::INFO,
            DatetimeNamesMonthDangiV1::INFO,
            DatetimeNamesYearDangiV1::INFO,
        ),
        (
            "ko-u-ca-chinese",
            DatetimePatternsDateChineseV1::INFO,
            DatetimeNamesMonthChineseV1::INFO,
            DatetimeNamesYearChineseV1::INFO,
        ),
        (
            "ja-u-ca-chinese",
            DatetimePatternsDateChineseV1::INFO,
            DatetimeNamesMonthChineseV1::INFO,
            DatetimeNamesYearChineseV1::INFO,
        ),
        (
            "en-u-ca-chinese",
            DatetimePatternsDateChineseV1::INFO,
            DatetimeNamesMonthChineseV1::INFO,
            DatetimeNamesYearChineseV1::INFO,
        ),
        (
            "en-u-ca-dangi",
            DatetimePatternsDateDangiV1::INFO,
            DatetimeNamesMonthDangiV1::INFO,
            DatetimeNamesYearDangiV1::INFO,
        ),
        (
            "en-u-ca-hebrew",
            DatetimePatternsDateHebrewV1::INFO,
            DatetimeNamesMonthHebrewV1::INFO,
            DatetimeNamesYearHebrewV1::INFO,
        ),
        (
            "ar-u-ca-hebrew",
            DatetimePatternsDateHebrewV1::INFO,
            DatetimeNamesMonthHebrewV1::INFO,
            DatetimeNamesYearHebrewV1::INFO,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let language = tag.split('-').next().unwrap();
        let mut packed = BlobBuilder::new();
        for (info, attr) in [
            (DecimalSymbolsV1::INFO, ""),
            (DecimalDigitsV1::INFO, "latn"),
            (d, "ym0d"),
            (m, "3"),
            (m, "5"),
            // Numeric months load the root's numeric month names.
            (m, "1"),
            (y, "3"),
            (y, "4"),
            (y, "5"),
            (CalendarJapaneseModernV1::INFO, ""),
            // Unresolved Hijri loads the region's preference, as ICU does.
            (icu_calendar::provider::CalendarPreferredV1::INFO, ""),
        ] {
            let lang = if info.is_singleton
                || info == DecimalDigitsV1::INFO
                || info == icu_calendar::provider::CalendarPreferredV1::INFO
                || attr == "1"
            {
                "und"
            } else {
                language
            };
            let loc = lang.parse().unwrap();
            let mut req = DataRequest::default();
            req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
                DataMarkerAttributes::try_from_str(attr).unwrap(),
                &loc,
            );
            if let Ok(r) = DynamicDataProvider::<BufferMarker>::load_data(cat.provider(), info, req)
            {
                packed.insert_entry(
                    info,
                    r.metadata.checksum,
                    lang,
                    attr,
                    r.payload.get().to_vec(),
                );
            }
        }
        // A locale with its own numeric month names (ja's leap pattern)
        // loads those before the root's.
        let w = Wire::parse(&blob);
        let k = w.markers.iter().position(|x| x.0 == m.id.hashed().to_bytes()).unwrap();
        if let Some((_, _, at)) = w.markers[k].3.iter().find(|(l, a, _)| l == language.as_bytes() && a == b"1") {
            packed.insert_entry(m, w.markers[k].1, language, "1", w.payloads[*at].clone());
        }
        let input = packed.finish().unwrap();
        if tag == "he-u-ca-hebrew" {
            hebrew_wire = input.clone();
        }
        if tag == "ja-u-ca-japanese" {
            japanese_wire = input.clone();
        }
        if tag == "zh-u-ca-chinese" {
            chinese_wire = input.clone();
        }
        start(&format!("calendar_{i}"));
        println!("\tlet wire: Slice[u8]={}", lit(&input));
        println!("\tlet db: Slice[u8]={}", lit(&utc));
        println!("\tvar index: FixedArray[u32, 32]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
        println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
        let opts = DateTimeOptions {
            date_style: Some(StyleLength::Long),
            ..Default::default()
        };
        for epoch in [
            0,
            1556668800000,
            1707523200000,
            7258118400000,
            -1751760000000,
            -2524521600000,
            -62167219200000,
            1694044800000,
            1679616000000,
            4867603200000,
            342835200000,
            4446835200000,
            7300022400000,
            // A Chinese leap fourth month, Hebrew Adar I and Adar II.
            1590969600000,
            1708300800000,
            1710892800000,
        ]
        .into_iter()
        .chain(match tag {
            // Hebrew 5500 writes a hundred after the four hundreds.
            // Year 5620 follows a 356-day computed year (two days'
            // postponement); 10, 15 and 16 Tishrei 5785 write yod, tet-vav
            // and tet-zayin.
            "he-u-ca-hebrew" | "en-u-ca-hebrew" => vec![-7252934400000, -19875715200000, -3479414400000, -3479500800000, 1728691200000, 1729123200000, 1729209600000],
            // Buddhist year 0 (ISO -543).
            "en-u-ca-buddhist" => vec![-79289625600000],
            // Umm al-Qura's table starts at AH 1300.
            "en-u-ca-islamic-umalqura" => vec![-2763936000000, -2740348800000],
            // Ethiopic year -5500 is Amete Alem year 0.
            "en-u-ca-ethiopic" | "en-u-ca-ethioaa" => vec![-235449158400000, -235417622400000],
            _ => vec![],
        }) {
            // Long dates write month names; short ones numeric months,
            // which a Hebrew leap year writes from the root's leap rows.
            for (style, code) in [(opts.clone(), 2), (DateTimeOptions { date_style: Some(StyleLength::Short), ..Default::default() }, 4)] {
                let want = cat.format_datetime(tag, &style, epoch).unwrap();
                println!("\tif intl_datetime(src: wire, index: index.as_slice(), tag: {}, date: {code}, time: 0, zoned: false, zone: b\"\", db:, epoch: {epoch}, validate: false, edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={}: return false",lit(tag.as_bytes()),want.len());
                println!(
                    "\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false",
                    lit(want.as_bytes())
                );
            }
        }
        println!("\treturn true");
    }
    // MonthNames variant 5 (LeapPattern) still deserializes, though data
    // no longer uses it. Retag he's Hebrew LeapLinear names as it: the
    // names' offsets pass 127, so the table is not UTF-8 text.
    let retag = |b: &[u8], store: &[u8]| {
        let mut w = Wire::parse(b);
        let m = DatetimeNamesMonthHebrewV1::INFO;
        let k = w.markers.iter().position(|x| x.0 == m.id.hashed().to_bytes()).unwrap();
        let mut n = 0;
        for e in 0..w.markers[k].3.len() {
            let (l, _, at) = w.markers[k].3[e].clone();
            if l == b"he" && w.payloads[at][0] == 1 {
                let mut p = w.payloads[at].clone();
                p[0] = 5;
                if !store.is_empty() {
                    // The names, then the leap and base pattern stores.
                    let mut c = 1;
                    let mut items = vzv_split(&wire_bytes(&p, &mut c));
                    items.push(store.to_vec());
                    items.push(store.to_vec());
                    let body = vzv_join(&items);
                    p = vec![5];
                    wire_put(&mut p, body.len() as u64);
                    p.extend(body);
                }
                w.payloads.push(p);
                w.markers[k].3[e].2 = w.payloads.len() - 1;
                n += 1;
            }
        }
        assert!(n > 0);
        w.encode()
    };
    // ja's Chinese LeapNumeric pattern store, 閏{0}.
    let w = Wire::parse(&blob);
    let m = DatetimeNamesMonthChineseV1::INFO;
    let k = w.markers.iter().position(|x| x.0 == m.id.hashed().to_bytes()).unwrap();
    let (_, _, at) = w.markers[k].3.iter().find(|(l, a, _)| l == b"ja" && a == b"1").unwrap().clone();
    let mut c = 1;
    assert_eq!(w.payloads[at][0], 2);
    let leap_store = wire_bytes(&w.payloads[at], &mut c);
    for (name, store) in [("calendar_leap_pattern", &[][..]), ("calendar_leap_pattern_store", &leap_store[..])] {
    let (input, mut leap) = (retag(&hebrew_wire, store), IntlCatalogue::from_postcard(&retag(&blob, store)).unwrap());
    start(name);
    println!("\tlet wire: Slice[u8]={}", lit(&input));
    println!("\tlet db: Slice[u8]={}", lit(&utc));
    println!("\tvar index: FixedArray[u32, 32]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
    println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
    let long = DateTimeOptions { date_style: Some(StyleLength::Long), ..Default::default() };
    let mut shown = 0;
    for epoch in [0_i64, 1556668800000, 1707523200000, 1694044800000, 1679616000000, 1708300800000, 1710892800000] {
        match leap.format_datetime("he-u-ca-hebrew", &long, epoch) {
            Ok(want) => {
                shown += 1;
                println!("\tif intl_datetime(src: wire, index: index.as_slice(), tag: b\"he-u-ca-hebrew\", date: 2, time: 0, zoned: false, zone: b\"\", db:, epoch: {epoch}, validate: false, edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={}: return false", want.len());
                println!("\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false", lit(want.as_bytes()));
            }
            Err(e) => eprintln!("leap pattern {epoch}: {e}"),
        }
    }
    assert!(shown > 0);
    println!("\treturn true");
    }
    // A Chinese LeapPattern from zh's month names: the base month before
    // the 2020 leap fourth month writes its name through the base store.
    {
        let m = DatetimeNamesMonthChineseV1::INFO;
        let convert = |b: &[u8]| {
            let mut w = Wire::parse(b);
            let k = w.markers.iter().position(|x| x.0 == m.id.hashed().to_bytes()).unwrap();
            let mut n = 0;
            for e in 0..w.markers[k].3.len() {
                let (l, a, at) = w.markers[k].3[e].clone();
                let old = w.payloads[at].clone();
                if l != b"zh" || old[0] > 1 {
                    continue;
                }
                eprintln!("chinese leap pattern converts zh/{}", String::from_utf8_lossy(&a));
                let mut c = 1;
                let mut items = vzv_split(&wire_bytes(&old, &mut c));
                items.truncate(12);
                items.push(leap_store.clone());
                items.push(leap_store.clone());
                let body = vzv_join(&items);
                let mut p = vec![5];
                wire_put(&mut p, body.len() as u64);
                p.extend(body);
                w.payloads.push(p);
                w.markers[k].3[e].2 = w.payloads.len() - 1;
                n += 1;
            }
            assert!(n > 0);
            w.encode()
        };
        let input = convert(&chinese_wire);
        let mut leap = IntlCatalogue::from_postcard(&convert(&blob)).unwrap();
        start("calendar_chinese_leap_pattern");
        println!("\tlet wire: Slice[u8]={}", lit(&input));
        println!("\tlet db: Slice[u8]={}", lit(&utc));
        println!("\tvar index: FixedArray[u32, 32]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
        println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
        let long = DateTimeOptions { date_style: Some(StyleLength::Long), ..Default::default() };
        for epoch in [1588291200000_i64, 1590969600000, 1595203200000, 0] {
            let want = leap.format_datetime("zh-u-ca-chinese", &long, epoch).unwrap();
            eprintln!("chinese leap pattern {epoch}: {want}");
            println!("\tif intl_datetime(src: wire, index: index.as_slice(), tag: b\"zh-u-ca-chinese\", date: 2, time: 0, zoned: false, zone: b\"\", db:, epoch: {epoch}, validate: false, edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={}: return false", want.len());
            println!("\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false", lit(want.as_bytes()));
        }
        println!("\treturn true");
    }
    // JapaneseEras after Reiwa: ICU keeps one later era with a start
    // date it can pack and an ASCII code, NUL-padded with nothing after
    // the padding. Each variant is judged by Rust formatting a Showa date.
    let w0 = Wire::parse(&blob);
    let eras = w0.get(CalendarJapaneseModernV1::INFO, "und", "");
    let mut at = 0;
    let rows = wire_bytes(&eras, &mut at);
    assert!(at == eras.len() && rows.len() % 22 == 0);
    let era = |year: i32, month: u8, day: u8, code: &[u8]| {
        let mut r = rows.clone();
        r.extend_from_slice(&year.to_le_bytes());
        r.extend_from_slice(&[month, day]);
        let mut c = [0u8; 16];
        c[..code.len()].copy_from_slice(code);
        r.extend_from_slice(&c);
        let mut p = Vec::new();
        wire_put(&mut p, r.len() as u64);
        p.extend(r);
        p
    };
    let mut formats = Vec::new();
    start("calendar_eras");
    let long = DateTimeOptions { date_style: Some(StyleLength::Long), ..Default::default() };
    for (i, p) in [
        era(2030, 5, 1, b"newera"),
        era(2030, 5, 1, b"ab\0c"),
        era(2030, 16, 1, b"newera"),
        era(2030, 15, 31, b"newera"),
        era(2089, 1, 0, b"newera"),
        era(2090, 1, 1, b"newera"),
        era(2030, 5, 1, b"NewEra"),
        era(2020, 5, 1, b"early"),
        // Two later rows: ICU keeps only the last.
        {
            let mut r = rows.clone();
            for (year, code) in [(2027i32, &b"mid"[..]), (2030, &b"newera"[..])] {
                r.extend_from_slice(&year.to_le_bytes());
                r.extend_from_slice(&[1, 1]);
                let mut c = [0u8; 16];
                c[..code.len()].copy_from_slice(code);
                r.extend_from_slice(&c);
            }
            let mut p = Vec::new();
            wire_put(&mut p, r.len() as u64);
            p.extend(r);
            p
        },
    ]
    .into_iter()
    .enumerate()
    {
        let mut w = Wire::parse(&blob);
        w.set(CalendarJapaneseModernV1::INFO, "und", "", p.clone());
        let ok = match IntlCatalogue::from_postcard(&w.encode()).unwrap().format_datetime("ja-u-ca-japanese", &long, 0) {
            Ok(_) => true,
            Err(e) => {
                assert!(e.contains("Deserialize"), "{e}");
                false
            }
        };
        assert!(i > 1 || ok == (i == 0));
        println!("\tif intl_payload_ok(data: {}, slot: 16)!={ok}: return false", lit(&p));
        if ok {
            formats.push((i, p));
        }
    }
    println!("\treturn true");
    // A later era counts from its start only when ICU keeps it.
    let utc = std::fs::read("utc.bin").unwrap();
    for (i, p) in formats {
        let mut w = Wire::parse(&japanese_wire);
        w.set(CalendarJapaneseModernV1::INFO, "und", "", p.clone());
        let input = w.encode();
        let mut whole = Wire::parse(&blob);
        whole.set(CalendarJapaneseModernV1::INFO, "und", "", p);
        let mut cat = IntlCatalogue::from_postcard(&whole.encode()).unwrap();
        start(&format!("calendar_eras_format_{i}"));
        println!("\tlet wire: Slice[u8]={}", lit(&input));
        println!("\tlet db: Slice[u8]={}", lit(&utc));
        println!("\tvar index: FixedArray[u32, 32]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
        println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
        for epoch in [0, 1843430400000, 1924992000000, 3818448000000] {
            let want = cat.format_datetime("ja-u-ca-japanese", &long, epoch).unwrap();
            println!("\tif intl_datetime(src: wire, index: index.as_slice(), tag: b\"ja-u-ca-japanese\", date: 2, time: 0, zoned: false, zone: b\"\", db:, epoch: {epoch}, validate: false, edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={}: return false", want.len());
            println!("\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false", lit(want.as_bytes()));
        }
        println!("\treturn true");
    }
}

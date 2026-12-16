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

fn locales() {
    use icu_locale_core::Locale;
    start("locales");
    println!("\tvar key: FixedArray[u8, 1024]=fixed_new()");
    let mut long = String::from("en");
    for n in (0..70).rev() {
        long.push_str(&format!("-aaaa{n:03}"));
    }
    for tag in [
        long.as_str(),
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
        "en-US",
        "AZ-ZZ",
        "en-t-a9-foo",
        "en-t-a9-xy",
        "en-t-en-Latn-US-fonipa",
        "en-t-en-CA-US",
        "en-t-en-abcde",
        "en-t-en-XX-CA",
        "en-t-en-333",
        "en-abcde-abcde",
        "en-u",
        "en-u-x",
        "en-t-abcde",
        "en-a-zz-a-yy",
        "en-u-ca-ca",
        "en-u-nu",
        "en-u-nu-true",
        "en-Latn-us",
        "en-u-12",
        "en-1901-abcde",
        "en-001-1901",
        "en-US-abcde-1901",
        "en_US",
        "zh-cmn",
        "en-x",
        "en-u-a0",
        "root",
        "en-t-de",
        "en-t-de-u-hc-h23",
        "en-x-0",
        "fr-u-nu-arab-hc-h23-ca-gregory",
        "en-u-foo-bar-nu-arab",
        "en-u-nu-arab-nu-latn",
        "en-US-t-en-h0-hybrid",
        "en-x-1",
    ] {
        let input = lit(tag.as_bytes());
        match tag.parse::<Locale>() {
            Ok(mut loc)=>{
                loc.extensions.private.clear();
                loc.extensions.transform.clear();
                loc.extensions.other.clear();
                let printed=loc.to_string();
                let packed=(u64::from(u32::try_from(loc.id.to_string().len()).unwrap()))|((u64::from(u32::try_from(printed.len()).unwrap()))<<32);
                println!("\tif intl_locale(tag: {input}, all_unicode: true, edit key: key.as_mut_slice())!={packed}: return false");
                println!("\tif true:\n\t\tif not key.as_slice().eq_at(0, {}): return false",lit(printed.as_bytes()));
            }
            Err(e)=>{
                let errors = ["The given language subtag is invalid", "Invalid subtag", "Invalid extension", "Duplicated extension"];
                let id=errors.iter().position(|s| *s==e.to_string()).unwrap()+1;
                println!("\tif intl_parse(tag: {input}, all_unicode: true, edit key: key.as_mut_slice())!={id}: return false");
                println!("\tif intl_locale(tag: {input}, all_unicode: true, edit key: key.as_mut_slice())!=0: return false");
            }
        }
    }
    println!("\treturn true");
}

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
            "he-u-ca-hebrew" | "en-u-ca-hebrew" => vec![-7252934400000, -19875715200000],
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
        for epoch in [0, 1924992000000, 3818448000000] {
            let want = cat.format_datetime("ja-u-ca-japanese", &long, epoch).unwrap();
            println!("\tif intl_datetime(src: wire, index: index.as_slice(), tag: b\"ja-u-ca-japanese\", date: 2, time: 0, zoned: false, zone: b\"\", db:, epoch: {epoch}, validate: false, edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={}: return false", want.len());
            println!("\tif true:\n\t\tif not dst.as_slice().eq_at(0, {}): return false", lit(want.as_bytes()));
        }
        println!("\treturn true");
    }
}

// ICU's PluralOperands keep 18 fraction digits: f, t and w come from
// those, with t and w dropping trailing zeros. Rules on them in these
// locales see numbers whose 18th place is 0 or that run past it.
fn plural_digits() {
    let blob = pack_base(&PackFilter {
        locales: Some(&["lv", "is", "mk", "hr", "sl", "da", "fil", "br"]),
        calendars: Some(&["gregory"]),
    })
    .unwrap();
    let mut cat = IntlCatalogue::from_postcard(&blob).unwrap();
    for l in ["lv", "is", "mk", "hr", "sl", "da", "fil", "br"] {
        start(&format!("plural_digits_{l}"));
        println!("\tlet data: Slice[u8]={}", raw(&cat, PluralsCardinalV1::INFO, l, ""));
        for v in [1.1e-19, 2.1e-19, 1.000001e-17, 1.000011e-17, 1.1e-17, 1.01e-16, 2.1e-18, 1.1e-18, 1e-18, 0.1, 1.21, 0.000000000000000011] {
            let want = cat.select_plural(l, PluralKind::Cardinal, v).unwrap();
            let id = ["zero", "one", "two", "few", "many", "other"].iter().position(|s| *s == want).unwrap();
            println!("\tif intl_plural(data:, bits: {})!={id}: return false", f64::to_bits(v));
        }
        println!("\treturn true");
    }
}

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

// The blob wire form, enough to replace one entry's payload. The 1M
// provider mutation (oracle/providers.rs) found these damaged payloads
// answering differently in K; each replays here as a fixed vector.
struct Wire {
    payloads: Vec<Vec<u8>>,
    markers: Vec<([u8; 4], Option<u64>, bool, Vec<(Vec<u8>, Vec<u8>, usize)>)>,
}
fn wire_var(b: &[u8], at: &mut usize) -> u64 {
    let (mut v, mut shift) = (0u64, 0);
    loop {
        let x = b[*at];
        *at += 1;
        v |= u64::from(x & 127) << shift;
        if x < 128 {
            return v;
        }
        shift += 7;
    }
}
fn wire_bytes(b: &[u8], at: &mut usize) -> Vec<u8> {
    let n = wire_var(b, at) as usize;
    *at += n;
    b[*at - n..*at].to_vec()
}
fn wire_put(b: &mut Vec<u8>, mut n: u64) {
    while n >= 128 {
        b.push((n as u8 & 127) | 128);
        n >>= 7;
    }
    b.push(n as u8);
}
impl Wire {
    fn parse(b: &[u8]) -> Wire {
        assert_eq!(&b[..8], b"EXICU02\0");
        let mut at = 8;
        let payloads = (0..wire_var(b, &mut at)).map(|_| wire_bytes(b, &mut at)).collect();
        let markers = (0..wire_var(b, &mut at))
            .map(|_| {
                let hash = [b[at], b[at + 1], b[at + 2], b[at + 3]];
                at += 4;
                at += 1;
                let checksum = (b[at - 1] == 1).then(|| wire_var(b, &mut at));
                at += 1;
                let singleton = b[at - 1] == 1;
                let entries = (0..wire_var(b, &mut at))
                    .map(|_| (wire_bytes(b, &mut at), wire_bytes(b, &mut at), wire_var(b, &mut at) as usize))
                    .collect();
                (hash, checksum, singleton, entries)
            })
            .collect();
        Wire { payloads, markers }
    }
    fn encode(&self) -> Vec<u8> {
        let mut b = b"EXICU02\0".to_vec();
        wire_put(&mut b, self.payloads.len() as u64);
        for p in &self.payloads {
            wire_put(&mut b, p.len() as u64);
            b.extend_from_slice(p);
        }
        wire_put(&mut b, self.markers.len() as u64);
        for (hash, checksum, singleton, entries) in &self.markers {
            b.extend_from_slice(hash);
            match checksum {
                Some(c) => {
                    b.push(1);
                    wire_put(&mut b, *c);
                }
                None => b.push(0),
            }
            b.push(u8::from(*singleton));
            wire_put(&mut b, entries.len() as u64);
            for (l, a, i) in entries {
                wire_put(&mut b, l.len() as u64);
                b.extend_from_slice(l);
                wire_put(&mut b, a.len() as u64);
                b.extend_from_slice(a);
                wire_put(&mut b, *i as u64);
            }
        }
        b
    }
    fn find(&self, m: DataMarkerInfo, loc: &str, attr: &str) -> (usize, usize) {
        let hash = m.id.hashed().to_bytes();
        let k = self.markers.iter().position(|x| x.0 == hash).unwrap();
        // A locale without its own entry reads the root one; a singleton
        // has the empty locale.
        let at = |loc: &str| {
            self.markers[k].3.iter().position(|(l, a, _)| l == loc.as_bytes() && a == attr.as_bytes())
        };
        let e = at(loc).or_else(|| at("und")).or_else(|| at("")).unwrap_or_else(|| panic!("no {loc}/{attr} in {:?}", m.id));
        (k, e)
    }
    fn get(&self, m: DataMarkerInfo, loc: &str, attr: &str) -> Vec<u8> {
        let (k, e) = self.find(m, loc, attr);
        self.payloads[self.markers[k].3[e].2].clone()
    }
    fn set(&mut self, m: DataMarkerInfo, loc: &str, attr: &str, payload: Vec<u8>) {
        let (k, e) = self.find(m, loc, attr);
        self.payloads.push(payload);
        self.markers[k].3[e].2 = self.payloads.len() - 1;
    }
    // A blob of just these entries, as K reads them.
    fn pack(&self, list: &[(DataMarkerInfo, &str, &str)]) -> Vec<u8> {
        let mut b = BlobBuilder::new();
        for &(m, loc, attr) in list {
            let (k, e) = self.find(m, loc, attr);
            let loc = String::from_utf8(self.markers[k].3[e].0.clone()).unwrap();
            b.insert_entry(m, self.markers[k].1, &loc, attr, self.get(m, &loc, attr));
        }
        b.finish().unwrap()
    }
}

// A VarZeroVec16 body: items out, items in.
fn vzv_split(t: &[u8]) -> Vec<Vec<u8>> {
    let n = usize::from(u16::from_le_bytes([t[0], t[1]]));
    let at = |i: usize| if i == 0 { 2 * n } else { 2 * n + usize::from(u16::from_le_bytes([t[2 * i], t[2 * i + 1]])) };
    (0..n).map(|i| t[at(i)..if i + 1 < n { at(i + 1) } else { t.len() }].to_vec()).collect()
}
fn vzv_join(items: &[Vec<u8>]) -> Vec<u8> {
    let mut t = u16::try_from(items.len()).unwrap().to_le_bytes().to_vec();
    let mut end = 0;
    for item in &items[..items.len() - 1] {
        end += item.len();
        t.extend_from_slice(&u16::try_from(end).unwrap().to_le_bytes());
    }
    for item in items {
        t.extend_from_slice(item);
    }
    t
}

// A VarZeroVec16 of strings in Postcard: length, count, offsets, bytes.
fn vzv(names: &[&str]) -> Vec<u8> {
    let mut body = (names.len() as u16).to_le_bytes().to_vec();
    let mut at = 0u16;
    for n in &names[..names.len() - 1] {
        at += n.len() as u16;
        body.extend_from_slice(&at.to_le_bytes());
    }
    for n in names {
        body.extend_from_slice(n.as_bytes());
    }
    let mut b = vec![];
    wire_put(&mut b, body.len() as u64);
    b.extend(body);
    b
}

fn mutated(blob: &[u8]) {
    use icu_calendar::provider::CalendarPreferredV1;
    use icu_datetime::provider::{names::*, semantic_skeletons::*, time_zones::*};
    use icu_experimental::dimension::provider::currency::{
        essentials::CurrencyEssentialsV1, fractions::CurrencyFractionsV1,
    };
    use icu_time::provider::{iana::TimezoneIdentifiersIanaCoreV1, TimezonePeriodsV1};
    let base = Wire::parse(blob);
    let open = |w: &Wire| IntlCatalogue::from_postcard(&w.encode()).unwrap();
    let dates: &[(DataMarkerInfo, &str, &str)] = &[
        (DecimalSymbolsV1::INFO, "en", ""),
        (DecimalDigitsV1::INFO, "und", "latn"),
        (DatetimePatternsDateGregorianV1::INFO, "en", "ym0d"),
        (DatetimePatternsDateGregorianV1::INFO, "en", "ym0de"),
        (DatetimeNamesWeekdayV1::INFO, "en", "5"),
        (DatetimeNamesMonthGregorianV1::INFO, "en", "5"),
        (DatetimeNamesMonthGregorianV1::INFO, "en", "3"),
        (DatetimeNamesMonthGregorianV1::INFO, "und", "1"),
        (DatetimeNamesYearGregorianV1::INFO, "en", "3"),
        (DatetimeNamesDayperiodV1::INFO, "en", "3"),
        (DatetimePatternsTimeV1::INFO, "en", "j"),
        (DatetimePatternsTimeV1::INFO, "und", "h0"),
        (DatetimePatternsGlueV1::INFO, "en", "mdtz"),
        (DatetimePatternsGlueV1::INFO, "en", "mtz"),
        (DatetimePatternsGlueV1::INFO, "en", "mdt"),
        (DatetimePatternsGlueV1::INFO, "en", "ldt"),
        (TimezoneNamesEssentialsV1::INFO, "en", ""),
        (TimezoneNamesSpecificShortV1::INFO, "", ""),
        (TimezoneIdentifiersIanaCoreV1::INFO, "", ""),
        (TimezonePeriodsV1::INFO, "", ""),
        (CalendarPreferredV1::INFO, "und", ""),
    ];
    let month = DatetimeNamesMonthGregorianV1::INFO;
    let time = DatetimePatternsTimeV1::INFO;
    let mut cases: Vec<(&str, Wire, &str, Option<StyleLength>, Option<StyleLength>, Option<&str>, i64)> = vec![];
    use StyleLength::*;
    // Numeric months read the loaded names: Linear names print a name,
    // a non-canonical Numeric tag prints the number, and a missing name
    // prints the month code.
    let mut w = Wire::parse(blob);
    w.set(month, "und", "1", base.get(month, "en", "3"));
    cases.push(("linear", w, "en", Some(Short), None, None, -1));
    let mut w = Wire::parse(blob);
    assert_eq!(base.get(month, "und", "1"), [4]);
    w.set(month, "und", "1", vec![0x84, 0x80, 0x00]);
    cases.push(("tag", w, "en", Some(Short), None, None, -1));
    let mut w = Wire::parse(blob);
    let mut one = vec![0];
    one.extend(vzv(&["Jan"]));
    w.set(month, "und", "1", one);
    cases.push(("code", w, "en", Some(Short), None, None, -1));
    // A weekday or day period without a name prints ICU's fallback.
    let mut w = Wire::parse(blob);
    w.set(DatetimeNamesWeekdayV1::INFO, "en", "5", vzv(&["Sun"]));
    cases.push(("weekday", w, "en", Some(Full), None, None, 0));
    let mut w = Wire::parse(blob);
    w.set(DatetimeNamesDayperiodV1::INFO, "en", "3", vzv(&["xm"]));
    cases.push(("am", w, "en", None, Some(Short), None, 3600000));
    let mut w = Wire::parse(blob);
    w.set(DatetimeNamesDayperiodV1::INFO, "en", "3", vzv(&["xm"]));
    cases.push(("pm", w, "en", None, Some(Short), None, 46800000));
    let mut w = Wire::parse(blob);
    w.set(DatetimeNamesDayperiodV1::INFO, "en", "3", vzv(&["xm"]));
    cases.push(("noon", w, "en", None, Some(Short), None, 43200000));
    // An explicit hour cycle rewrites the hour field of whatever time
    // pattern loads, here a 12-hour pattern served for h23.
    let mut w = Wire::parse(blob);
    w.set(time, "und", "h0", base.get(time, "en", "j"));
    cases.push(("cycle", w, "en-u-hc-h23", None, Some(Short), None, 46800000));
    // A header whose six variant cells all name pattern 7 (I6) points
    // past the three English time patterns: ICU formats the empty one.
    let mut w = Wire::parse(blob);
    let mut j = base.get(time, "en", "j");
    assert!(j[0] >= 128 && j[1] >= 128 && j[2] < 128);
    j[..3].copy_from_slice(&[0xf8, 0xff, 0x7f]);
    w.set(time, "en", "j", j);
    cases.push(("empty", w, "en", Some(Medium), Some(Short), None, 0));
    // A glue literal outside the BMP: the lead item byte holds the
    // char's bits 16..20.
    let mut w = Wire::parse(blob);
    let mut g = base.get(DatetimePatternsGlueV1::INFO, "en", "mdt");
    let at = g.windows(3).position(|x| x == [0, 0, b',']).unwrap();
    assert_eq!(at % 3, g.len() % 3);
    g[at..at + 3].copy_from_slice(&[0x01, 0xf6, 0x00]);
    w.set(DatetimePatternsGlueV1::INFO, "en", "mdt", g);
    cases.push(("glue", w, "en", Some(Medium), Some(Short), None, 0));
    // A trie value that resolves Paris to a fixed zone: the offsets
    // disagree, so the zone and its offset become unknown.
    let mut w = Wire::parse(blob);
    let mut iana = base.get(TimezoneIdentifiersIanaCoreV1::INFO, "", "");
    let at = iana.windows(6).position(|x| x == b"ris\x95_d").unwrap();
    iana[at + 4] = 0x80;
    w.set(TimezoneIdentifiersIanaCoreV1::INFO, "", "", iana);
    cases.push(("fixed", w, "en", None, Some(Long), Some("Europe/Paris"), 0));
    let db = std::fs::read("paris.bin").unwrap();
    for (name, w, tag, d, t, z, ms) in cases {
        let opts = DateTimeOptions {
            date_style: d,
            time_style: t,
            time_zone: z.map(String::from),
        };
        let want = open(&w).format_datetime(tag, &opts, ms).unwrap();
        start(&format!("dates_damaged_{name}"));
        println!("\tlet wire: Slice[u8]={}", lit(&w.pack(dates)));
        println!("\tlet db: Slice[u8]={}", lit(&db));
        println!("\tvar index: FixedArray[u32, 64]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
        println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
        println!("\tif intl_datetime(src: wire, index: index.as_slice(), tag: {}, date: {}, time: {}, zoned: {}, zone: {}, db:, epoch: {ms}, validate: false, edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())!={}: return false",lit(tag.as_bytes()),d.map_or(0,|x|x as u32+1),t.map_or(0,|x|x as u32+1),z.is_some(),lit(z.unwrap_or("").as_bytes()),want.len());
        println!("\treturn dst.as_slice().eq_at(0, {})", lit(want.as_bytes()));
    }
    // Pattern fields no shipped pattern holds, put in the English date
    // and time patterns: ICU judges each, formatting or refusing it.
    // A refusal is K's packed failure: class, field and earlier field.
    let date = DatetimePatternsDateGregorianV1::INFO;
    let edit = |m: DataMarkerInfo, attr: &str, from: &[u8], to: &[u8]| {
        let mut w = Wire::parse(blob);
        let mut p = base.get(m, "en", attr);
        let at = p.windows(3).position(|x| x == from).unwrap();
        p[at..at + 3].copy_from_slice(to);
        w.set(m, "en", attr, p);
        w
    };
    let edit_all = |m: DataMarkerInfo, attr: &str, from: &[u8], to: &[u8]| {
        let mut w = Wire::parse(blob);
        let mut p = base.get(m, "en", attr);
        let mut n = 0;
        while let Some(at) = p.windows(3).position(|x| x == from) {
            p[at..at + 3].copy_from_slice(to);
            n += 1;
        }
        assert!(n > 0);
        w.set(m, "en", attr, p);
        w
    };
    type Fail = Option<(u64, u64, u64)>;
    let mut fields: Vec<(&str, Wire, Vec<(DataMarkerInfo, &str, &str)>, &str, Option<StyleLength>, Option<StyleLength>, Option<&str>, i64, Fail)> = vec![];
    // ModifiedJulianDay g is numeric; EEEEEE reads the short weekdays.
    fields.push(("mjd", edit(date, "ym0d", b"\x80\x20\x04", b"\x80\x43\x01"), vec![], "en", Some(Long), None, None, 1704153600000, None));
    // Day of year D and day of week in month F, on the year's last day.
    fields.push(("day_of_year", edit(date, "ym0d", b"\x80\x20\x04", b"\x80\x41\x03"), vec![], "en", Some(Long), None, None, 1735603200000, None));
    fields.push(("week_in_month", edit(date, "ym0d", b"\x80\x20\x04", b"\x80\x42\x01"), vec![], "en", Some(Long), None, None, 1735603200000, None));
    fields.push(("weekday_six", edit(date, "ym0d", b"\x80\x20\x04", b"\x80\x50\x06"), vec![(DatetimeNamesWeekdayV1::INFO, "en", "6")], "en", Some(Long), None, None, 1704153600000, None));
    // Local weekday e in one or two letters is not supported.
    fields.push(("local_weekday", edit(date, "ym0d", b"\x80\x20\x04", b"\x80\x51\x01"), vec![], "en", Some(Long), None, None, 1704153600000, None));
    // MMMM and LLLL share one names storage under different attributes.
    fields.push(("standalone_conflict", edit(date, "ym0d", b"\x80\x40\x01", b"\x80\x21\x04"), vec![(month, "en", "5s")], "en", Some(Long), None, None, 1704153600000, None));
    // The largest scalar is a valid literal.
    fields.push(("max_literal", edit(date, "ym0d", b"\x00\x00\x20", b"\x10\xff\xff"), vec![], "en", Some(Long), None, None, 1704153600000, None));
    // A zone field inside a time pattern (O, OOOO) formats in ICU
    // ("1:GMT+01:00:00 AM GMT+1"); K formats zones only through the zone
    // glue and refuses it (-3). BLOCKERS.md records the remainder.
    let _ = edit_all;
    // Without -u-hc the time pattern is the j one, even when h exists.
    {
        let mut w = Wire::parse(blob);
        let h = base.get(time, "und", "h0");
        let hash = time.id.hashed().to_bytes();
        let k = w.markers.iter().position(|x| x.0 == hash).unwrap();
        w.payloads.push(h);
        let at = w.payloads.len() - 1;
        w.markers[k].3.push((b"en".to_vec(), b"h".to_vec(), at));
        fields.push(("default_cycle", w, vec![(time, "en", "h")], "en", None, Some(Short), None, 46800000, None));
    }
    for (name, w, extra, tag, d, t, z, ms, fail) in fields {
        let opts = DateTimeOptions {
            date_style: d,
            time_style: t,
            time_zone: z.map(String::from),
        };
        let mut list = dates.to_vec();
        list.extend(extra);
        let input = w.pack(&list);
        let got = open(&w).format_datetime(tag, &opts, ms);
        eprintln!("pattern field {name}: {got:?}");
        start(&format!("dates_field_{name}"));
        println!("\tlet wire: Slice[u8]={}", lit(&input));
        println!("\tlet db: Slice[u8]={}", lit(&db));
        println!("\tvar index: FixedArray[u32, 64]=fixed_new()\n\tvar scratch: FixedArray[u8, 1024]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()");
        println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
        println!("\tlet r=intl_datetime(src: wire, index: index.as_slice(), tag: {}, date: {}, time: {}, zoned: {}, zone: {}, db:, epoch: {ms}, validate: false, edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())",lit(tag.as_bytes()),d.map_or(0,|x|x as u32+1),t.map_or(0,|x|x as u32+1),z.is_some(),lit(z.unwrap_or("").as_bytes()));
        match (got, fail) {
            (Ok(want), None) => {
                println!("\tif r!={}: return false", want.len());
                println!("\treturn dst.as_slice().eq_at(0, {})", lit(want.as_bytes()));
            }
            (Err(text), Some((class, field, previous))) => {
                let shown = |f: u64| error_field(f);
                let want = match class {
                    4 => format!("DateTimeFormatter({tag}): A field {} conflicts with a previously loaded field {}.", shown(field), shown(previous)),
                    _ => format!("DateTimeFormatter({tag}): The field {} symbol is not supported in that length.", shown(field)),
                };
                assert_eq!(text, want);
                // The host prints the class, field and earlier field.
                println!("\tif r> -4294967296: return false");
                println!("\tlet e=as_u64(0-r)");
                println!("\treturn ((e>>32)&15)=={class} and ((e>>36)&8191)=={field} and ({class}!=4 or ((e>>50)&8191)=={previous})");
            }
            (got, fail) => panic!("{name}: {got:?} against {fail:?}"),
        }
    }
    // Currency patterns: an alpha index past the table falls back to the
    // standard pattern; a standard index past it is ICU's empty pattern.
    let essentials = CurrencyEssentialsV1::INFO;
    let fractions = base.get(CurrencyFractionsV1::INFO, "und", "");
    let digits = base.get(DecimalDigitsV1::INFO, "und", "latn");
    let symbols = base.get(DecimalSymbolsV1::INFO, "en", "");
    let real = base.get(essentials, "en", "");
    let table = {
        let mut at = 0;
        wire_bytes(&real, &mut at);
        at
    };
    for (name, offset, value) in [("alpha", 2, 1234.5), ("standard", 0, 1234.5), ("negative", 0, -1234.5)] {
        let mut p = real.clone();
        // The first pair is (standard, None): the alpha index follows it.
        assert_eq!(p[table + 1], 0);
        p[table + offset] = 0x80;
        let mut w = Wire::parse(blob);
        w.set(essentials, "en", "", p.clone());
        let opts = NumberOptions {
            style: NumberStyle::Currency { code: "USD".into(), display: CurrencyDisplay::Code },
            ..Default::default()
        };
        let want = open(&w).format_number("en", &opts, value).unwrap();
        start(&format!("money_damaged_{name}"));
        writer();
        answer(format!("intl_currency(essentials: {}, fractions: {}, symbol: b\"\", code: b\"USD\", symbols: {}, digits: {}, compact: b\"\", rules: b\"\", bits: {}, minimum: 256, maximum: 256, edit rendered: work.as_mut_slice(), edit sample: aux.as_mut_slice(), edit tmp: extra.as_mut_slice(), edit dst: dst.as_mut_slice())", lit(&p), lit(&fractions), lit(&symbols), lit(&digits), f64::to_bits(value)), &want);
    }
    // Currency precision: CurrencyFractions::resolve binary-searches the
    // keys, a map value packs digits and rounding in nibbles, and
    // apply_precision rounds R5/R20/R50 in increments of 5, 2 and 5 at
    // magnitude -digits or -digits+1.
    let fraction_payload = |keys: &[&str], values: &[u8], digits: u8, rounding: u8| {
        let mut p = Vec::new();
        p.push((keys.len() * 3) as u8);
        for k in keys {
            p.extend_from_slice(k.as_bytes());
        }
        p.push(values.len() as u8);
        p.extend_from_slice(values);
        p.extend_from_slice(&[digits, rounding, 0, 0]);
        p
    };
    let rounding_cases: [(&str, Vec<u8>, f64); 13] = [
        ("r5", fraction_payload(&[], &[], 2, 1), 1234.57),
        ("r5_carry", fraction_payload(&[], &[], 2, 1), 9.999),
        ("r20", fraction_payload(&[], &[], 2, 2), 1234.57),
        ("r20_tie", fraction_payload(&[], &[], 2, 2), 1234.5),
        ("r50", fraction_payload(&[], &[], 2, 3), 1234.57),
        ("r50_tens", fraction_payload(&[], &[], 0, 3), 1234.5),
        ("r20_tens", fraction_payload(&[], &[], 0, 2), 1230.0),
        ("r50_one", fraction_payload(&[], &[], 1, 3), 99.8),
        ("r20_wide", fraction_payload(&[], &[], 255, 2), 1234.5),
        ("map", fraction_payload(&["AAA", "USD", "ZZZ"], &[0x02, 0xff, 0x31, 0xff, 0x02, 0xff], 2, 0), 1234.57),
        ("map_unknown", fraction_payload(&["AAA", "USD", "ZZZ"], &[0x02, 0xff, 0x53, 0xff, 0x02, 0xff], 2, 0), 1234.5678),
        ("unsorted", fraction_payload(&["ZZZ", "USD", "AAA"], &[0x02, 0xff, 0x31, 0xff, 0x02, 0xff], 2, 0), 1234.57),
        ("unsorted_hit", fraction_payload(&["USD", "ZZZ", "AAA"], &[0x31, 0xff, 0x02, 0xff, 0x02, 0xff], 2, 0), 1234.57),
    ];
    for (name, p, value) in rounding_cases {
        let mut w = Wire::parse(blob);
        w.set(CurrencyFractionsV1::INFO, "und", "", p.clone());
        let opts = NumberOptions {
            style: NumberStyle::Currency { code: "USD".into(), display: CurrencyDisplay::Code },
            ..Default::default()
        };
        let want = open(&w).format_number("en", &opts, value).unwrap();
        start(&format!("money_rounding_{name}"));
        writer();
        answer(format!("intl_currency(essentials: {}, fractions: {}, symbol: b\"\", code: b\"USD\", symbols: {}, digits: {}, compact: b\"\", rules: b\"\", bits: {}, minimum: 256, maximum: 256, edit rendered: work.as_mut_slice(), edit sample: aux.as_mut_slice(), edit tmp: extra.as_mut_slice(), edit dst: dst.as_mut_slice())", lit(&real), lit(&p), lit(&symbols), lit(&digits), f64::to_bits(value)), &want);
    }
    // CurrencyEssentials::get_negative and get_positive over the English
    // rows: the standard and alpha pairs, an alpha negative that differs,
    // a negative index past the table (the positive pattern with a sign)
    // and a standard row with no placeholders.
    let rows: Vec<String> = {
        let mut at = 0;
        let body = wire_bytes(&real, &mut at);
        let n = usize::from(u16::from_le_bytes([body[0], body[1]]));
        let mut starts = vec![0usize];
        for k in 1..n {
            starts.push(usize::from(u16::from_le_bytes([body[2 * k], body[2 * k + 1]])));
        }
        let data = &body[2 * n..];
        starts.push(data.len());
        (0..n).map(|k| String::from_utf8(data[starts[k]..starts[k + 1]].to_vec()).unwrap()).collect()
    };
    let essentials_of = |rows: &[&str], pairs: [(u8, Option<u8>); 4]| {
        let mut p = vzv(rows);
        for (standard, negative) in pairs {
            p.push(standard);
            match negative {
                None => p.push(0),
                Some(x) => p.extend_from_slice(&[1, x]),
            }
        }
        p
    };
    let r: Vec<&str> = rows.iter().map(String::as_str).collect();
    assert_eq!(r.len(), 4);
    assert_eq!(essentials_of(&r, [(0, None), (1, None), (0, Some(2)), (1, Some(3))]), real);
    let plain = [(0, None), (1, None)];
    for (name, table, head, value) in [
        ("alpha_some", r.clone(), [(0, None), (1, Some(2))], -1234.5),
        ("both_some", r.clone(), [(0, Some(2)), (1, Some(3))], -1234.5),
        ("alpha_zero", r.clone(), [(0, None), (1, Some(0))], -1234.5),
        ("missing_negative", r.clone(), [(0, Some(9)), (1, Some(9))], -1234.5),
        ("same_negative", r.clone(), [(0, Some(2)), (1, Some(2))], -1234.5),
        ("no_placeholders", vec!["\u{0}\u{1}", r[1], r[2], r[3]], plain, 1234.5),
    ] {
        let p = essentials_of(&table, [head[0], head[1], plain[0], plain[1]]);
        let mut w = Wire::parse(blob);
        w.set(essentials, "en", "", p.clone());
        let opts = NumberOptions {
            style: NumberStyle::Currency { code: "USD".into(), display: CurrencyDisplay::Code },
            ..Default::default()
        };
        let want = open(&w).format_number("en", &opts, value).unwrap();
        start(&format!("money_negative_{name}"));
        writer();
        answer(format!("intl_currency(essentials: {}, fractions: {}, symbol: b\"\", code: b\"USD\", symbols: {}, digits: {}, compact: b\"\", rules: b\"\", bits: {}, minimum: 256, maximum: 256, edit rendered: work.as_mut_slice(), edit sample: aux.as_mut_slice(), edit tmp: extra.as_mut_slice(), edit dst: dst.as_mut_slice())", lit(&p), lit(&fractions), lit(&symbols), lit(&digits), f64::to_bits(value)), &want);
    }
    // An empty symbol selects CurrencyPatternsNoCurrencyV1; without that
    // marker ICU reports it missing (class 2).
    {
        use icu_experimental::dimension::provider::currency::no_currency::CurrencyPatternsNoCurrencyV1;
        use icu_experimental::dimension::provider::currency::{essentials::CurrencyEssentialsV1, fractions::CurrencyFractionsV1, symbols::CurrencySymbolsV1};
        let none = CurrencyPatternsNoCurrencyV1::INFO;
        let hash = u32::from_be_bytes(none.id.hashed().to_bytes());
        assert_eq!(hash, 1618687730);
        let sym = base.get(CurrencySymbolsV1::INFO, "en", "USD");
        let mut at = 0;
        let body = wire_bytes(&sym, &mut at);
        assert!(body.len() > 1 && at == sym.len());
        let empty = vec![1, body[0]];
        let mut w = Wire::parse(blob);
        w.set(CurrencySymbolsV1::INFO, "en", "USD", empty);
        let opts = NumberOptions {
            style: NumberStyle::Currency { code: "USD".into(), display: CurrencyDisplay::Symbol },
            ..Default::default()
        };
        let err = open(&w).format_number("en", &opts, 1.0).unwrap_err();
        assert!(err.contains("Missing data for marker") && err.contains(&format!("{:?}", none.id)), "{err}");
        let mut b = BlobBuilder::new();
        for (m, loc, attr) in [
            (DecimalSymbolsV1::INFO, "en", ""),
            (DecimalDigitsV1::INFO, "und", "latn"),
            (CurrencyFractionsV1::INFO, "und", ""),
            (CurrencyEssentialsV1::INFO, "en", ""),
            (CurrencySymbolsV1::INFO, "en", "USD"),
        ] {
            let (k, e) = w.find(m, loc, attr);
            let loc = String::from_utf8(w.markers[k].3[e].0.clone()).unwrap();
            b.insert_entry(m, w.markers[k].1, &loc, attr, w.get(m, &loc, attr));
        }
        b.register_marker(icu_experimental::dimension::provider::currency::symbols::CurrencyDecimalSymbolsV1::INFO);
        start("money_empty_symbol");
        println!("\tlet wire: Slice[u8]={}", lit(&b.finish().unwrap()));
        println!("\tvar index: FixedArray[u32, 32]=fixed_new()\n\tvar scratch: FixedArray[u8, 256]=fixed_new()\n\tvar state: FixedArray[u64, 5128]=fixed_new()\n\tvar keys: FixedArray[u8, 512]=fixed_new()\n\tvar work: FixedArray[u8, 1024]=fixed_new()\n\tvar aux: FixedArray[u8, 1024]=fixed_new()\n\tvar extra: FixedArray[u8, 1024]=fixed_new()\n\tvar dst: FixedArray[u8, 512]=fixed_new()\n\tvar ends: FixedArray[u32, 1]=fixed_new()");
        println!("\tif intl_decode(src: wire, edit index: index.as_mut_slice())<0: return false");
        println!("\treturn intl_call(src: wire, index: index.as_slice(), tag: b\"en\", category: 0, options: 66, code: b\"USD\", bits: {}, minimum: 256, maximum: 256, text: b\"\", ends: ends.as_slice().take(0), edit scratch: scratch.as_mut_slice(), edit state: state.as_mut_slice(), edit keys: keys.as_mut_slice(), edit work: work.as_mut_slice(), edit aux: aux.as_mut_slice(), edit extra: extra.as_mut_slice(), edit dst: dst.as_mut_slice())==0-as_i64({hash}+(as_u64(2)<<32))", f64::to_bits(1.0));
    }
    // Payloads ICU's deserializer refuses: the K checks must refuse them
    // and still accept the real payload.
    start("validate_damaged");
    let currency = NumberOptions {
        style: NumberStyle::Currency { code: "USD".into(), display: CurrencyDisplay::Symbol },
        ..Default::default()
    };
    let refuse = |w: &Wire, call: &dyn Fn(&mut IntlCatalogue) -> Result<String, String>| {
        let err = call(&mut open(w)).unwrap_err();
        assert!(err.contains("Deserialize"), "{err}");
    };
    // Fractions: the default's Rounding variant is at most 3.
    let mut p = fractions.clone();
    let n = p.len();
    assert_eq!(&p[n - 3..], [0, 0, 0]);
    p[n - 3] = 4;
    let mut w = Wire::parse(blob);
    w.set(CurrencyFractionsV1::INFO, "und", "", p.clone());
    refuse(&w, &|c| c.format_number("en", &currency, 1.0));
    println!("\tif not intl_payload_ok(data: {}, slot: 9): return false", lit(&fractions));
    println!("\tif intl_payload_ok(data: {}, slot: 9): return false", lit(&p));
    // Essentials: the fourth index pair's Option tag is 0 or 1. In the
    // English data it is Some, followed by its index.
    let mut p = real.clone();
    let n = p.len();
    assert_eq!(p[n - 2], 1);
    p[n - 2] = 2;
    let mut w = Wire::parse(blob);
    w.set(essentials, "en", "", p.clone());
    refuse(&w, &|c| c.format_number("en", &currency, 1.0));
    println!("\tif not intl_payload_ok(data: {}, slot: 8): return false", lit(&real));
    println!("\tif intl_payload_ok(data: {}, slot: 8): return false", lit(&p));
    // Essentials: a double placeholder pattern needs two distinct keys.
    let mut p = real.clone();
    let mut at = 0;
    let body = wire_bytes(&real, &mut at);
    let count = usize::from(u16::from_le_bytes([body[0], body[1]]));
    let start_of = at - body.len() + 2 * count;
    assert!(p[start_of] < 128 && p[start_of + 1] < 128);
    p[start_of + 1] = (p[start_of + 1] & !1) | (p[start_of] & 1);
    let mut w = Wire::parse(blob);
    w.set(essentials, "en", "", p.clone());
    refuse(&w, &|c| c.format_number("en", &currency, 1.0));
    println!("\tif intl_payload_ok(data: {}, slot: 8): return false", lit(&p));
    // Plural rules: a relation's operand is 0..7.
    let rules = base.get(PluralsCardinalV1::INFO, "en", "");
    let mut p = rules.clone();
    let lead = p.iter().position(|&b| b & 63 <= 7 && b & 192 != 0).unwrap();
    p[lead] |= 63;
    let mut w = Wire::parse(blob);
    w.set(PluralsCardinalV1::INFO, "en", "", p.clone());
    refuse(&w, &|c| c.select_plural("en", PluralKind::Cardinal, 1.0).map(String::from));
    println!("\tif intl_category(data: {}, digits: b\"0\")==6: return false", lit(&rules));
    println!("\tif intl_category(data: {}, digits: b\"0\")!=6: return false", lit(&p));
    // Essentials cut after the fourth pair's Some tag: its index is
    // missing.
    let mut w = Wire::parse(blob);
    w.set(essentials, "en", "", real[..real.len() - 1].to_vec());
    refuse(&w, &|c| c.format_number("en", &currency, 1.0));
    println!("\tif intl_payload_ok(data: {}, slot: 8): return false", lit(&real[..real.len() - 1]));
    // PackedPatterns: a u32 header, then a VarZeroVec of plural
    // elements over pattern items.
    let pattern = DatetimePatternsDateGregorianV1::INFO;
    let medium = DateTimeOptions { date_style: Some(StyleLength::Medium), ..Default::default() };
    let packed = base.get(pattern, "en", "ym0d");
    let mut at = 0;
    let header = wire_var(&packed, &mut at);
    let body = wire_bytes(&packed, &mut at);
    assert_eq!(at, packed.len());
    let with_body = |body: &[u8]| {
        let mut p = Vec::new();
        wire_put(&mut p, header);
        wire_put(&mut p, body.len() as u64);
        p.extend_from_slice(body);
        p
    };
    assert_eq!(with_body(&body), packed);
    println!("\tif not intl_payload_ok(data: {}, slot: 11): return false", lit(&packed));
    // A header past u32 in a fifth varint byte.
    let wide = header + (1 << 32);
    let mut p: Vec<u8> = (0..4).map(|i| ((wide >> (7 * i)) & 127) as u8 | 128).collect();
    p.push((wide >> 28) as u8);
    wire_put(&mut p, body.len() as u64);
    p.extend_from_slice(&body);
    let mut w = Wire::parse(blob);
    w.set(pattern, "en", "ym0d", p.clone());
    refuse(&w, &|c| c.format_datetime("en", &medium, 0));
    println!("\tif intl_payload_ok(data: {}, slot: 11): return false", lit(&p));
    // Each element with a special: lead 0x80, the default items' length,
    // then a VarZeroSlice of (category, items). ICU reads it; a category
    // above 6 does not deserialize.
    let items = vzv_split(&body);
    assert!(items.iter().any(|e| e[0] == 0) && items.iter().all(|e| e[0] < 16 && e.len() < 256));
    for (category, ok) in [(0x10u8, true), (0x70, false)] {
        let special: Vec<Vec<u8>> = items
            .iter()
            .map(|e| {
                let mut v = vec![0x80 | e[0], (e.len() - 1) as u8];
                v.extend_from_slice(&e[1..]);
                let mut row = vec![category];
                row.extend_from_slice(&e[1..]);
                v.extend(vzv_join(&[row]));
                v
            })
            .collect();
        let p = with_body(&vzv_join(&special));
        let mut w = Wire::parse(blob);
        w.set(pattern, "en", "ym0d", p.clone());
        if ok {
            assert_eq!(open(&w).format_datetime("en", &medium, 0), open(&base).format_datetime("en", &medium, 0));
        } else {
            refuse(&w, &|c| c.format_datetime("en", &medium, 0));
        }
        println!("\tif intl_payload_ok(data: {}, slot: 11)!={ok}: return false", lit(&p));
    }
    // TimezonePeriods: a period row is two bytes and five-byte entries.
    let periods = base.get(TimezonePeriodsV1::INFO, "und", "");
    let mut at = 1;
    let trie = wire_bytes(&periods, &mut at);
    let list = wire_bytes(&periods, &mut at);
    let mut p = vec![periods[0]];
    wire_put(&mut p, trie.len() as u64);
    p.extend_from_slice(&trie);
    wire_put(&mut p, list.len() as u64 + 1);
    p.extend_from_slice(&list);
    p.push(0);
    p.extend_from_slice(&periods[at..]);
    let mut w = Wire::parse(blob);
    w.set(TimezonePeriodsV1::INFO, "und", "", p.clone());
    let zoned = DateTimeOptions { date_style: None, time_style: Some(StyleLength::Full), time_zone: Some("America/Los_Angeles".into()) };
    refuse(&w, &|c| c.format_datetime("en", &zoned, 0));
    println!("\tif not intl_payload_ok(data: {}, slot: 14): return false", lit(&periods));
    println!("\tif intl_payload_ok(data: {}, slot: 14): return false", lit(&p));
    // CalendarPreference is one byte; an empty payload fails to load.
    let pref = CalendarPreferredV1::INFO;
    let k = base.markers.iter().position(|x| x.0 == pref.id.hashed().to_bytes()).unwrap();
    let (loc, attr, _) = base.markers[k].3[0].clone();
    let loc = String::from_utf8(loc).unwrap();
    let attr = String::from_utf8(attr).unwrap();
    let mut w = Wire::parse(blob);
    w.set(pref, &loc, &attr, vec![]);
    let err = open(&w).format_datetime("en", &DateTimeOptions::default(), 0).unwrap_err();
    assert!(err.contains("Deserialize"), "{err}");
    println!("\tlet prefs: Slice[u8]={}", lit(&w.pack(&[(pref, &loc, &attr)])));
    println!("\tvar index: FixedArray[u32, 8]=fixed_new()");
    println!("\tif intl_decode(src: prefs, edit index: index.as_mut_slice())<0: return false");
    println!("\treturn intl_calendar_id(src: prefs, index: index.as_slice(), locale: {}, calendar: b\"\")==257", lit(loc.as_bytes()));
}

// The Debug form of icu_datetime's ErrorField for K's kind<<5 | length.
fn error_field(field: u64) -> String {
    let kind = field >> 5;
    let length = field & 31;
    let symbol = match kind {
        0 => "Era".to_string(),
        16..=19 => format!("Year({})", ["Calendar", "Cyclic", "RelatedIso", "Extended"][(kind - 16) as usize]),
        32 | 33 => format!("Month({})", ["Format", "StandAlone"][(kind - 32) as usize]),
        64..=67 => format!(
            "Day({})",
            ["DayOfMonth", "DayOfYear", "DayOfWeekInMonth", "ModifiedJulianDay"][(kind - 64) as usize]
        ),
        80..=82 => format!("Weekday({})", ["Format", "Local", "StandAlone"][(kind - 80) as usize]),
        96..=98 => format!("DayPeriod({})", ["AmPm", "NoonMidnight", "Flexible"][(kind - 96) as usize]),
        112..=114 => format!("Hour({})", ["H11", "H12", "H23"][(kind - 112) as usize]),
        128 => "Minute".to_string(),
        144 | 145 => format!("Second({})", ["Second", "MillisInDay"][(kind - 144) as usize]),
        160..=165 => format!(
            "TimeZone({})",
            ["SpecificNonLocation", "LocalizedOffset", "GenericNonLocation", "Location", "Iso", "IsoWithZ"]
                [(kind - 160) as usize]
        ),
        177..=185 => format!("DecimalSecond(Subsecond{})", kind - 176),
        _ => format!("Unknown({kind})"),
    };
    let length = match length {
        1..=6 => ["One", "Two", "Three", "Four", "Five", "Six"][(length - 1) as usize].to_string(),
        17..=21 => format!(
            "NumericOverride({})",
            ["Hanidec", "Hanidays", "Hebr", "Romanlow", "Jpnyear"][(length - 17) as usize]
        ),
        _ => format!("Unknown({length})"),
    };
    format!("ErrorField(Field {{ symbol: {symbol}, length: {length} }})")
}

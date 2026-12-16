// The wire editor and the edited-provider vectors; included by render.rs.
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
    // A day period before the month: its names must survive the month load.
    fields.push(("period_first", edit(date, "ym0de", b"\x80\x50\x04", b"\x80\x60\x01"), vec![], "en", Some(Full), None, None, 1704153600000, None));
    // A year before the common era writes the abbreviated era.
    fields.push(("era_bce", Wire::parse(blob), vec![], "en", Some(Medium), None, None, -77901177600000, None));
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

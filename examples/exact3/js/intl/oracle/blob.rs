use exact_js_intl_catalogue::blob::BlobBuilder;
use icu_provider::buf::BufferMarker;

fn marker(name: &'static str, singleton: bool) -> DataMarkerInfo {
    let mut m =
        DataMarkerInfo::from_id(icu_provider::marker::DataMarkerId::from_name(name).unwrap());
    m.is_singleton = singleton;
    m
}

fn hash(marker: DataMarkerInfo) -> u32 {
    u32::from_be_bytes(marker.id.hashed().to_bytes())
}

fn decode(bytes: &[u8]) {
    let src = lit(bytes);
    match PostcardBlobProvider::from_bytes(bytes) {
        Err(e) => {
            let errors = [
                "invalid icu.postcard magic header",
                "Hit the end of buffer, expected more data",
                "Found a varint that didn't terminate. Is the usize too big for this platform?",
                "Found a bool that wasn't 0 or 1",
                "Tried to parse invalid utf-8",
                "Found an Option discriminant that wasn't 0 or 1",
            ];
            let err = errors.iter().position(|s| e.ends_with(s)).unwrap() + 1;
            println!("\tif intl_decode(src: {src}, edit index: idx.as_mut_slice())!= -{err}: return false");
        }
        Ok(p) => {
            println!(
                "\tif intl_decode(src: {src}, edit index: idx.as_mut_slice())<0: return false"
            );
            println!(
                "\tif idx[0]!={} or idx[1]!={}: return false",
                p.unique_payload_count(),
                p.marker_count()
            );
        }
    }
}

fn load(bytes: &[u8], m: DataMarkerInfo, loc: &str, attr: &str, prefix: bool) {
    let p = PostcardBlobProvider::from_bytes(bytes).unwrap();
    let locale: DataLocale = loc.parse().unwrap();
    let mut req = DataRequest::default();
    req.id = DataIdentifierBorrowed::for_marker_attributes_and_locale(
        DataMarkerAttributes::try_from_str(attr).unwrap(),
        &locale,
    );
    req.metadata.attributes_prefix_match = prefix;
    let priority = m.fallback_config.priority as u32;
    let result = DynamicDataProvider::<BufferMarker>::load_data(&p, m, req);
    let status = match &result {
        Ok(_) => 0,
        Err(e) if e.kind == DataErrorKind::MarkerNotFound => 1,
        Err(e) if e.kind == DataErrorKind::IdentifierNotFound => 2,
        Err(e) => panic!("{e}"),
    };
    println!("\tif intl_load(src: wire, index: idx.as_slice(), hash: {}, locale: {}, attr: {}, prefix: {prefix}, priority: {priority}, edit resolved: resolved.as_mut_slice(), edit meta: meta.as_mut_slice())!={status}: return false",hash(m),lit(loc.as_bytes()),lit(attr.as_bytes()));
    if let Ok(r) = result {
        let mut tag = r
            .metadata
            .locale
            .map(|l| l.to_string())
            .unwrap_or_default()
            .into_bytes();
        tag.push(0);
        println!(
            "\tif true:\n\t\tif not resolved.as_slice().eq_at(0, {}): return false",
            lit(&tag)
        );
        let data = r.payload.get();
        println!(
            "\tif meta[1]!={} or not wire.eq_at(as_u32(meta[0]), {}): return false",
            data.len(),
            lit(data)
        );
        println!(
            "\tif (meta[2]&1)!={} or meta[3]!={}: return false",
            u8::from(r.metadata.checksum.is_some()),
            r.metadata.checksum.unwrap_or_default()
        );
    }
}

fn blobs() {
    let a = marker("IntlTestV1", false);
    let b = marker("IntlSingleV1", true);
    let c = marker("IntlEmptyV1", true);
    let d = marker("IntlMissingV1", false);
    let ops = [
        (a, None, None),
        (c, None, None),
        (a, None, Some(("fr", "abb", "ancien"))),
        (a, Some(u64::MAX), Some(("und", "", "root"))),
        (b, Some(0), Some(("en", "z", "x"))),
        (a, Some(4), Some(("en", "", "root"))),
        (a, None, Some(("fr", "aaa", "雪"))),
        (a, None, Some(("fr", "abb", "new"))),
        (a, None, Some(("fr", "aa", "exact"))),
        (a, None, None),
    ];
    let make = |len| {
        let mut builder = BlobBuilder::new();
        for &(m, sum, entry) in &ops[..len] {
            if let Some((l, t, data)) = entry {
                builder.insert_entry(m, sum, l, t, data.as_bytes().to_vec());
            } else {
                builder.register_marker(m);
            }
        }
        builder.finish().unwrap()
    };
    let empty = make(0);
    begin("decode");
    println!("\tvar idx: FixedArray[u32, 128]=fixed_new()");
    println!("\tvar raw: FixedArray[u8, 10]=fixed_new()");
    println!("\tif intl_init(edit dst: raw.as_mut_slice())!=10 or not raw.as_slice().eq_at(0, {}): return false",lit(&empty));
    decode(b"NOT_ICU");
    decode(b"NOT_ICU!\x00\x00");
    decode(&empty);
    // Malformed sequence counts can exceed u32 on the 64-bit reference.
    // The first malformed element still decides the diagnostic.
    for body in [
        &[
            0, 218, 169, 240, 251, 162, 103, 113, 119, 45, 169, 0, 174, 63,
        ][..],
        &[
            145, 164, 177, 218, 145, 132, 33, 193, 246, 173, 168, 139, 194, 245, 220, 211, 64,
        ],
        &[
            0, 132, 207, 212, 189, 168, 209, 208, 97, 127, 21, 247, 166, 117,
        ],
        &[0, 1, 0, 0, 0, 0, 0, 0, 128, 128, 128, 128, 16, 1, 255],
        &[0, 128, 128, 128, 128, 16],
        &[0, 255, 255, 255, 255, 15, 0, 0, 0, 0, 2],
    ] {
        decode(&[&empty[..8], body].concat());
    }
    for body in [
        b"" as &[u8],
        b"\x00",
        b"\x00\x00trail",
        b"\x00\x01abcd\x02",
        b"\x00\x01abcd\x00\x02",
        b"\x00\x01abcd\x00\x00\x01\x01\xff\x00\x00",
        b"\x00\x02abcd\x00\x00\x00abcd\x00\x01\x00",
        &[255; 10],
        b"\x00\x01abcd\x00\x00\x01\x00\x00\xff\xff\xff\xff\x10",
    ] {
        decode(&[&empty[..8], body].concat());
    }
    let mut seed = 7421;
    for _ in 0..12 {
        decode(&[&empty[..8], &rng(&mut seed).to_le_bytes()].concat());
    }
    println!("\treturn true");
    for (i, &(m, sum, entry)) in ops.iter().enumerate() {
        begin(&format!("insert_{i}"));
        let (loc, attr, data) = entry.unwrap_or_default();
        let bytes = make(i + 1);
        let call=format!("intl_insert(src: {}, hash: {}, singleton: {}, insert: {}, has: {}, checksum: {}, locale: {}, attr: {}, data: {}, edit dst: ",lit(&make(i)),hash(m),m.is_singleton,entry.is_some(),sum.is_some(),sum.unwrap_or_default(),lit(loc.as_bytes()),lit(attr.as_bytes()),lit(data.as_bytes()));
        println!("\tvar dst: FixedArray[u8, 512]=fixed_new()");
        println!(
            "\tif {call}dst.as_mut_slice().take_mut({}))!= -1: return false",
            bytes.len() - 1
        );
        println!(
            "\tif {call}dst.as_mut_slice())!={}: return false",
            bytes.len()
        );
        println!("\treturn dst.as_slice().eq_at(0, {})", lit(&bytes));
    }
    begin("provider");
    let bytes = make(ops.len());
    println!("\tlet wire: Slice[u8]={}", lit(&bytes));
    println!("\tvar idx: FixedArray[u32, 128]=fixed_new()\n\tvar seen: FixedArray[u32, 128]=fixed_new()\n\tvar rows: FixedArray[u64, 10]=fixed_new()\n\tvar resolved: FixedArray[u8, 64]=fixed_new()\n\tvar meta: FixedArray[u64, 4]=fixed_new()");
    decode(&bytes);
    let p = PostcardBlobProvider::from_bytes(&bytes).unwrap();
    println!("\tif not intl_breakdown(src: wire, index: idx.as_slice(), edit seen: seen.as_mut_slice(), edit rows: rows.as_mut_slice()): return false");
    println!("\tvar hex: FixedArray[u8, 8]=fixed_new()");
    for (i, (h, n, size)) in p.marker_byte_breakdown().into_iter().enumerate() {
        println!("\tif intl_hash_text(hash: as_u32(rows[{}]>>32), edit dst: hex.as_mut_slice())!=8: return false",i*2);
        println!(
            "\tif true:\n\t\tif not hex.as_slice().eq_at(0, {}): return false",
            lit(h.as_bytes())
        );
        let key = (u64::from_str_radix(&h, 16).unwrap() << 32) | n as u64;
        println!(
            "\tif rows[{}]!={key} or rows[{}]!={size}: return false",
            i * 2,
            i * 2 + 1
        );
    }
    for (m, l, t, prefix) in [
        (a, "fr", "a", true),
        (a, "fr", "a", false),
        (a, "fr", "aa", true),
        (a, "fr", "abb", false),
        (a, "en", "", false),
        (a, "es", "", false),
        (b, "fr", "bb", false),
        (c, "en", "", true),
        (d, "en", "", false),
    ] {
        load(&bytes, m, l, t, prefix);
    }
    println!("\treturn true");
    let mut ordered = [a, b];
    ordered.sort_by_key(|m| hash(*m));
    let mut builder = BlobBuilder::new();
    for (i, m) in ordered.into_iter().enumerate() {
        builder.insert_entry(m, None, "und", "", vec![255; i + 1]);
    }
    let bytes = builder.finish().unwrap();
    let sorted = PostcardBlobProvider::from_bytes(&bytes)
        .unwrap()
        .marker_byte_breakdown();
    begin("breakdown_order");
    println!("\tlet wire: Slice[u8]={}", lit(&bytes));
    println!("\tvar idx: FixedArray[u32, 6]=fixed_new()\n\tvar seen: FixedArray[u32, 2]=fixed_new()\n\tvar rows: FixedArray[u64, 4]=fixed_new()\n\tvar resolved: FixedArray[u8, 64]=fixed_new()\n\tvar meta: FixedArray[u64, 4]=fixed_new()");
    decode(&bytes);
    println!("\tif not intl_breakdown(src: wire, index: idx.as_slice(), edit seen: seen.as_mut_slice(), edit rows: rows.as_mut_slice()): return false");
    for (i, (h, _, size)) in sorted.iter().enumerate() {
        println!(
            "\tif (rows[{}]>>32)!={} or rows[{}]!={size}: return false",
            2 * i,
            u32::from_str_radix(h, 16).unwrap(),
            2 * i + 1
        );
    }
    load(&bytes, a, "en", "", false);
    println!("\treturn true");
    let mut bad = bytes.clone();
    *bad.last_mut().unwrap() = 2;
    begin("missing_payload");
    println!("\tlet wire: Slice[u8]={}", lit(&bad));
    println!("\tvar idx: FixedArray[u32, 6]=fixed_new()\n\tvar resolved: FixedArray[u8, 64]=fixed_new()\n\tvar meta: FixedArray[u64, 4]=fixed_new()");
    decode(&bad);
    load(&bad, ordered[1], "und", "", false);
    println!("\treturn true");
}

fn fallback() {
    use icu_locale_fallback::provider::{LocaleLikelySubtagsLanguageV1, LocaleParentsV1};
    use icu_provider::fallback::LocaleFallbackPriority::*;
    let mut b = BlobBuilder::new();
    // Fixed-width ZeroMaps followed by the default (en,Latn,US) tuple.
    let tables =
        b"\x07en\0Shaw\x03GB\0\x06zh\0TW\0\x04Hant\x06en\0zh\0\x0eLatnUS\0HansCN\0en\0LatnUS\0";
    let parents = b"\x07\x01\x00en-AU\x0cen\0\0\0\0\0\0\x01001";
    b.insert_entry(
        LocaleLikelySubtagsLanguageV1::INFO,
        None,
        "",
        "",
        tables.to_vec(),
    );
    b.insert_entry(LocaleParentsV1::INFO, None, "", "", parents.to_vec());
    let mut m = marker("FallbackV1", false);
    for locale in [
        "en",
        "en-001",
        "und-US",
        "und-GB",
        "und-Latn",
        "zh-Hant",
        "und",
        "en-fonipa",
    ] {
        b.insert_entry(m, None, locale, "", locale.as_bytes().to_vec());
    }
    let bytes = b.finish().unwrap();
    begin("fallback");
    println!("\tlet wire: Slice[u8]={}", lit(&bytes));
    println!("\tvar idx: FixedArray[u32, 128]=fixed_new()\n\tvar resolved: FixedArray[u8, 64]=fixed_new()\n\tvar meta: FixedArray[u64, 4]=fixed_new()");
    decode(&bytes);
    for (priority, locale) in [
        (Language, "en-AU"),
        (Language, "en-Latn-US"),
        (Language, "zh-TW"),
        (Language, "en-US-fonipa-u-sd-usca"),
        (Region, "en-US"),
        (Region, "en-Shaw"),
        (Script, "zh-Latn"),
        (Script, "en-US"),
        (Language, "ja"),
        (Language, "fil"),
    ] {
        m.fallback_config.priority = priority;
        load(&bytes, m, locale, "", false);
    }
    println!("\treturn true");

    // Force the exact request to reference the first absent payload.
    // Its parent still exists and must be returned with the resolved tag.
    let mut broken = BlobBuilder::new();
    broken.insert_entry(
        LocaleLikelySubtagsLanguageV1::INFO,
        None,
        "",
        "",
        tables.to_vec(),
    );
    broken.insert_entry(LocaleParentsV1::INFO, None, "", "", parents.to_vec());
    broken.insert_entry(m, None, "en-001", "", vec![255]);
    broken.insert_entry(m, None, "en-AU", "", vec![1]);
    let mut bad = broken.finish().unwrap();
    let pos = bad.windows(7).position(|v| v == b"\x05en-AU\0").unwrap();
    bad[pos + 7] = 4;
    begin("fallback_payload");
    println!("\tlet wire: Slice[u8]={}", lit(&bad));
    println!("\tvar idx: FixedArray[u32, 12]=fixed_new()\n\tvar resolved: FixedArray[u8, 64]=fixed_new()\n\tvar meta: FixedArray[u64, 4]=fixed_new()");
    decode(&bad);
    load(&bad, m, "en-AU", "", false);
    println!("\treturn true");

    for (i, changed) in [9, 19, 32, 22, 0, 30, 2].into_iter().enumerate() {
        let mut b = BlobBuilder::new();
        let mut bad = tables.to_vec();
        bad[changed] = 255;
        b.insert_entry(LocaleLikelySubtagsLanguageV1::INFO, None, "", "", bad);
        b.insert_entry(LocaleParentsV1::INFO, None, "", "", parents.to_vec());
        for locale in ["en-001", "und"] {
            b.insert_entry(m, None, locale, "", locale.as_bytes().to_vec());
        }
        let bytes = b.finish().unwrap();
        begin(&format!("bad_fallback_{i}"));
        println!("\tlet wire: Slice[u8]={}", lit(&bytes));
        println!("\tvar idx: FixedArray[u32, 128]=fixed_new()\n\tvar resolved: FixedArray[u8, 64]=fixed_new()\n\tvar meta: FixedArray[u64, 4]=fixed_new()");
        decode(&bytes);
        load(&bytes, m, "en-AU", "", false);
        println!("\treturn true");
    }
}

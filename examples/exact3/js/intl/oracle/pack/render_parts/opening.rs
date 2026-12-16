// Opening providers: an empty blob, damaged and unchecked entries, a list
// joiner ICU rejects, the minimal blob of the two open payloads (written
// as minimal.bin and absent.bin for the provider stream) and the case
// mapping it serves. Included by render.rs.
fn opening(cat: &mut IntlCatalogue) {
    use icu_casemap::provider::CaseMapV1;
    use icu_time::provider::iana::TimezoneIdentifiersIanaCoreV1;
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
}

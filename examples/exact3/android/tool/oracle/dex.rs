fn dex_case(data: &[u8], save: bool) {
    let mut classes = HashSet::new();
    let mut adapted_classes = HashSet::new();
    let result = collect_dex_classes(data, &mut classes);
    let actual = adapted::collect_dex_classes(data, &mut adapted_classes);
    assert_eq!(result, actual, "DEX {data:?}");
    assert_eq!(classes, adapted_classes, "DEX {data:?}");
    for class in ["Lcom/exact/hello/MainActivity;", "Lbad;"] {
        assert_eq!(
            game_ref::defines_checked(data, class),
            adapted::defines_checked(data, class),
            "{class} {data:?}"
        );
    }
    if !save {
        return;
    }
    let code = match result {
        Ok(()) => 0,
        Err(text) => {
            let reasons = [
                "invalid magic",
                "unsupported version",
                "header_size",
                "header file_size",
                "unsupported DEX 041",
                "unsupported endian_tag",
                "string_ids table",
                "type_ids table",
                "class_defs table",
                "class_def[",
                "type_id[",
                "string_data_off 0x",
                "string_data_off out",
                "ULEB128 string length overflow",
                "non-canonical",
                "string_data missing NUL",
                "invalid 2-byte",
                "overlong 2-byte",
                "invalid 3-byte",
                "overlong 3-byte",
                "unpaired high",
                "unpaired low",
                "invalid MUTF-8 leading",
                "string_data utf16_size",
                "invalid class descriptor",
            ];
            reasons
                .iter()
                .position(|p| text.starts_with(&format!("malformed DEX: {p}")))
                .unwrap()
                + 1
        }
    };
    let mut answer=format!("var info: FixedArray[u32,5]=fixed_new()|var name: FixedArray[u8,256]=fixed_new()|return at_dex(dex: s,index: 0,edit name: name.as_mut_slice(),edit info: info.as_mut_slice())=={code}");
    if let Some(name) = classes.into_iter().next() {
        let hex = name
            .as_bytes()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        answer += &format!(
            " and info[0]==1 and info[1]=={} and name.as_slice().eq_at(0,b\"{hex}\")",
            name.len()
        );
    }
    emit("dex", data, answer);
}

fn dex_inputs() {
    let dex = fixtures::dex("exact.android.ExactActivity");
    dex_case(&dex, true);
    dex_case(&[], true);
    for i in [
        0,
        4,
        7,
        32,
        36,
        40,
        56,
        60,
        64,
        68,
        96,
        100,
        112,
        116,
        120,
        152,
        153,
        dex.len() - 1,
    ] {
        let mut bad = dex.clone();
        bad[i] = 255;
        dex_case(&bad, true);
    }
    for version in [b"037", b"038", b"039", b"040", b"041"] {
        let mut changed = dex.clone();
        changed[4..7].copy_from_slice(version);
        if version == b"041" {
            changed.splice(112..112, [0u8; 8]);
            for (i, n) in [
                (32, changed.len()),
                (36, 120),
                (60, 120),
                (68, 124),
                (100, 128),
                (120, 160),
            ] {
                changed[i..i + 4].copy_from_slice(&(n as u32).to_le_bytes());
            }
            dex_case(&changed, true);
            let size = changed.len() as u32;
            changed[112..116].copy_from_slice(&size.to_le_bytes());
        }
        dex_case(&changed, true);
    }
    for raw in [
        &b"\x80"[..],
        b"\x80\x80\x80\x80\x10",
        b"\x81\x00",
        b"\x03L\xc0\x81;\x00",
        b"\x03L\xc2;\x00",
        b"\x03L\xc3\x9f;\x00",
        b"\x03L\xe0\x80\x80;\x00",
        b"\x03L\xe2\x82\xac;\x00",
        b"\x04L\xed\xa0\x80\xed\xb0\x80;\x00",
        b"\x04L/x;\x00",
        b"\x03L\xed\xbf\xbf;\x00",
        b"\x03L\xed\xb0\x80;\x00",
        b"\x03L\xed\xa0\x80;\x00",
        b"\x03L\xed\xa0\x80\xe2\x82\xac;\x00",
        b"\x03L.;\x00",
        b"\x03L\xc0\x80;\x00",
        b"\x05L//z;\x00",
        b"\x03L\xff;\x00",
    ] {
        let mut changed = dex[..152].to_vec();
        changed.extend(raw);
        let size = changed.len() as u32;
        changed[32..36].copy_from_slice(&size.to_le_bytes());
        dex_case(&changed, true);
    }
    let mut seed = 0x523c1u64;
    let mut changed = dex.clone();
    let mut total = 0;
    for _ in 0..1000000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let i = (seed >> 32) as usize % dex.len();
        changed[i] = (seed >> 13) as u8;
        dex_case(&changed, false);
        changed[i] = dex[i];
        total += 1;
    }
    eprintln!("COUNT dex {total}");
    eprintln!("COUNT defines_checked {total}");
}

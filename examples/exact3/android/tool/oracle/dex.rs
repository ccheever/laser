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

// Table vectors for at_dex and at_defines (oracle/dex_table.lsrk).
const DEX_REASONS: [&str; 25] = [
    "invalid magic", "unsupported version", "header_size", "header file_size", "unsupported DEX 041",
    "unsupported endian_tag", "string_ids table", "type_ids table", "class_defs table", "class_def[",
    "type_id[", "string_data_off 0x", "string_data_off out", "ULEB128 string length overflow", "non-canonical",
    "string_data missing NUL", "invalid 2-byte", "overlong 2-byte", "invalid 3-byte", "overlong 3-byte",
    "unpaired high", "unpaired low", "invalid MUTF-8 leading", "string_data utf16_size", "invalid class descriptor",
];

fn dex_code(text: &str) -> u8 {
    if text.starts_with("hybrid APK contains duplicate DEX class definitions") {
        return 29;
    }
    DEX_REASONS.iter().position(|p| text.starts_with(&format!("malformed DEX: {p}"))).unwrap() as u8 + 1
}

// The numbers Rust's text shows, in the order K's info words give them.
fn dex_args(code: u8, text: &str) -> [u64; 3] {
    let nums: Vec<u64> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter_map(|t| match t.strip_prefix("0x") {
            Some(h) => u64::from_str_radix(h, 16).ok(),
            None => t.parse().ok(),
        })
        .collect();
    let pick = |idx: &[usize]| {
        let mut r = [0u64; 3];
        for (k, &i) in idx.iter().enumerate() {
            r[k] = nums[i];
        }
        r
    };
    match code {
        3 | 7..=9 | 24 => pick(&[0, 1]),
        4 => pick(&[0, 2]),
        5 => pick(&[1, 2]),
        6 | 12 => pick(&[0]),
        10 | 11 => pick(&[0, 1, 2]),
        _ => [0; 3],
    }
}

fn dex_answer(data: &[u8], x: &str, y: &str) -> Vec<u8> {
    let mut classes = HashSet::new();
    let result = collect_dex_classes(data, &mut classes);
    let mut adapted_classes = HashSet::new();
    assert_eq!(result, adapted::collect_dex_classes(data, &mut adapted_classes), "{data:?}");
    assert_eq!(classes, adapted_classes);
    let mut r = Vec::new();
    match &result {
        Ok(()) => {
            r.push(0);
            r.extend([0u8; 24]);
        }
        Err(text) => {
            let code = dex_code(text);
            r.push(code);
            for v in dex_args(code, text) {
                r.extend_from_slice(&v.to_le_bytes());
            }
        }
    }
    for target in [x, y] {
        let d = game_ref::defines_checked(data, target);
        assert_eq!(d, adapted::defines_checked(data, target), "{target} {data:?}");
        r.push(match d {
            Ok(true) => 0,
            Ok(false) => 28,
            Err(text) => dex_code(&text),
        });
    }
    match (&result, classes.len()) {
        (Ok(()), 1) => {
            let name = classes.iter().next().unwrap();
            assert!(name.len() < 255);
            r.push(name.len() as u8);
            r.extend_from_slice(name.as_bytes());
        }
        _ => r.push(255),
    }
    r
}

// A DEX of the given string data, type to string and class to type tables.
fn dex_build(strings: &[Vec<u8>], types: &[u32], classes: &[u32]) -> Vec<u8> {
    let sid = 0x70;
    let tid = sid + 4 * strings.len();
    let cdef = tid + 4 * types.len();
    let mut data = cdef + 32 * classes.len();
    let mut b = b"dex\n035\0".to_vec();
    b.resize(0x70, 0);
    for (at, v) in [(0x24, 0x70), (0x28, 0x1234_5678), (0x38, strings.len()), (0x3c, sid), (0x40, types.len()),
        (0x44, tid), (0x60, classes.len()), (0x64, cdef)] {
        b[at..at + 4].copy_from_slice(&(v as u32).to_le_bytes());
    }
    for s in strings {
        b.extend_from_slice(&(data as u32).to_le_bytes());
        data += s.len();
    }
    for t in types {
        b.extend_from_slice(&t.to_le_bytes());
    }
    for c in classes {
        b.extend_from_slice(&c.to_le_bytes());
        b.extend([0u8; 28]);
    }
    for s in strings {
        b.extend_from_slice(s);
    }
    let len = b.len() as u32;
    b[0x20..0x24].copy_from_slice(&len.to_le_bytes());
    b
}

fn uleb(mut v: u32) -> Vec<u8> {
    let mut r = Vec::new();
    loop {
        let b = (v & 127) as u8;
        v >>= 7;
        if v == 0 {
            r.push(b);
            return r;
        }
        r.push(b | 128);
    }
}

// UTF-16 units of MUTF-8 bytes, counting each lead byte once.
fn mutf8_units(s: &[u8]) -> u32 {
    s.iter().filter(|&&b| b & 0xc0 != 0x80).count() as u32
}

fn descriptor(body: &[u8], delta: i32) -> Vec<u8> {
    let mut r = uleb((mutf8_units(body) as i32 + delta) as u32);
    r.extend_from_slice(body);
    r.push(0);
    r
}

fn dex_name(i: usize) -> String {
    format!("p.N{i}")
}

fn fnv(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in s.bytes() {
        h = (h ^ b as u32).wrapping_mul(16777619);
    }
    h
}

fn dex_list_table(dexes: &[Vec<u8>], x: &str, y: &str) {
    let mut table = String::new();
    let mut records = 0;
    for (i, d) in dexes.iter().enumerate() {
        assert!(d.len() <= 1024);
        let mut r = (d.len() as u16).to_le_bytes().to_vec();
        r.extend_from_slice(d);
        r.extend(dex_answer(d, x, y));
        table.push_str(&hex(&r));
        records += 1;
        if records == CHUNK / 4 || i + 1 == dexes.len() {
            emit("dex", b"", format!("return tv_dex_list(t: b\"{table}\",records: {records},x: b\"{x}\",y: b\"{y}\")"));
            (table, records) = (String::new(), 0);
        }
    }
}

fn dex_tables() {
    // Every byte of the fixture, flipped twelve ways.
    let x = "exact.android.ExactActivity";
    let y = "exact.android.ExactActivityX";
    let base = fixtures::dex(x);
    let mut table = String::new();
    let mut records = 0;
    for j in 0..base.len() {
        for f in FLIPS {
            let mut d = base.clone();
            d[j] ^= f;
            let mut r = (j as u16).to_le_bytes().to_vec();
            r.push(f);
            r.extend(dex_answer(&d, x, y));
            table.push_str(&hex(&r));
            records += 1;
            if records == CHUNK {
                emit("dex", &base, format!("return tv_dex_flips(s:,t: b\"{table}\",records: {records},x: b\"{x}\",y: b\"{y}\")"));
                (table, records) = (String::new(), 0);
            }
        }
    }
    if records > 0 {
        emit("dex", &base, format!("return tv_dex_flips(s:,t: b\"{table}\",records: {records},x: b\"{x}\",y: b\"{y}\")"));
    }

    // Descriptor grammar: ULEB lengths, MUTF-8 edges, surrogates and the
    // characters a class descriptor refuses, each with the right length and
    // one unit off either way.
    let mut bodies: Vec<Vec<u8>> = Vec::new();
    let middles: Vec<&[u8]> = vec![
        b"a", b"", b"\xc0\x80", b"\xc1\x80", b"\xc1\xbf", b"\xc2\x80", b"\xc2\x7f", b"\xc2\xc0", b"\xdf\xbf", b"\xc0\x81",
        b"\xc0", b"\xe0\x80\x80", b"\xe0\x9f\xbf", b"\xe0\xa0\x80", b"\xe1\x80\x80", b"\xef\xbf\xbf", b"\xe0\xa0", b"\xe0",
        b"\xe2\x82\xac", b"\xe2\x02\xac", b"\xe2\x82\x2c", b"\xed\x9f\xbf", b"\xee\x80\x80",
        b"\xed\xa0\x80\xed\xb0\x80", b"\xed\xa0\x80\xed\xbf\xbf", b"\xed\xaf\xbf\xed\xb0\x80", b"\xed\xaf\xbf\xed\xbf\xbf",
        b"\xed\xa0\x80\xed\xaf\xbf", b"\xed\xa0\x80\xe2\x82\xac", b"\xed\xa0\x80A", b"\xed\xa0\x80", b"\xed\xa0\x80\xed\xc0\x80",
        b"\xed\xa0\x80\xed\xa0", b"\xed\xb0\x80", b"\xed\xbf\xbf", b"\xed\xa0\x80\xee\x80\x80", b"\xed\xa0\x80\xed\x9f\xbf",
        b"\x80", b"\xbf", b"\xf0\x9f\x98\x80", b"\xf8", b"\xff",
        b"\x1f", b" ", b"\x7e", b"\x7f", b"/", b"a/b", b"a//b", b"/a", b"a/", b";", b"[", b".", b"a.b", b"\x00",
        b"\xc3\xa9", b"\xe4\xb8\xad", b"\xed\xa0\x80\xef\xbf\xbf", b"\xed\xa0\x80\xef\xbf\xbe",
    ];
    let long = [b'a'; 125];
    let mut middles = middles;
    middles.push(&long);
    for m in &middles {
        let mut b = b"L".to_vec();
        b.extend_from_slice(m);
        b.push(b';');
        bodies.push(b);
    }
    for whole in [&b"La"[..], b"L", b";", b"a;", b"Xa;", b"La;b", b"[La;", b"La;;", b"\xc3\xa9a;", b"La\xc3\xa9",
        b"L\xe2\x82", b"L\xe2", b"La\xe2\x82", b"L\xed\xa0\x80\xed\xb0", b"L\xed\xa0\x80\xed", b"L\xc3"] {
        bodies.push(whole.to_vec());
    }
    let mut dexes = Vec::new();
    for b in &bodies {
        for delta in [0, -1, 1] {
            if mutf8_units(b) as i32 + delta >= 0 {
                dexes.push(dex_build(&[descriptor(b, delta)], &[0], &[0]));
            }
        }
    }
    // Lengths as ULEB128 of one to five bytes, canonical or not, around
    // the 32-bit limit, and data that ends inside the length or the text.
    for raw in [
        &b"\x03La;\x00"[..], b"\x83\x00La;\x00", b"\x83\x80\x00La;\x00", b"\x83\x80\x80\x80\x00La;\x00",
        b"\x80\x80\x80\x80\x0fLa;\x00", b"\x80\x80\x80\x80\x10La;\x00", b"\xff\xff\xff\xff\x0fLa;\x00",
        b"\xff\xff\xff\xff\x1fLa;\x00", b"\x80\x80\x80\x80\x80La;\x00", b"\x80\x00La;\x00", b"\x00\x00",
        b"\x80", b"\x80\x80", b"\x03La;", b"\x03", b"", b"\x83", b"\x03L\xe2", b"\x03L\xed\xa0\x80",
        b"\x83\x01La;\x00", b"\xff\x00La;\x00", b"\x7fLa;\x00",
    ] {
        dexes.push(dex_build(&[raw.to_vec()], &[0], &[0]));
    }
    // Header lengths at 112, 041 containers and empty tables.
    let fixture = fixtures::dex("a.b");
    for n in [111usize, 112, 113, 119, 120, 121] {
        let mut d = fixture.clone();
        d.resize(n, 0);
        dexes.push(d.clone());
        d[32..36].copy_from_slice(&(n as u32).to_le_bytes());
        dexes.push(d.clone());
        d[36..40].copy_from_slice(&(n.min(112) as u32).to_le_bytes());
        dexes.push(d);
    }
    let v41 = |d: &[u8], container: u32, offset: u32| {
        let mut c = d.to_vec();
        c[4..7].copy_from_slice(b"041");
        c.splice(112..112, [0u8; 8]);
        for (i, n) in [(32, c.len() as u32), (36, 120), (60, 120), (68, 124), (100, 128), (120, 160)] {
            c[i..i + 4].copy_from_slice(&n.to_le_bytes());
        }
        c[112..116].copy_from_slice(&container.to_le_bytes());
        c[116..120].copy_from_slice(&offset.to_le_bytes());
        c
    };
    let len41 = fixture.len() as u32 + 8;
    for (container, offset) in [(len41, 0), (len41, 1), (len41, 0x100), (len41 + 0x0100_0000, 0), (len41 + 0x0100_0000, 7), (0, 0)] {
        dexes.push(v41(&fixture, container, offset));
    }
    for n in [112usize, 115, 116, 119, 120] {
        let mut d = v41(&fixture, len41, 0);
        d.truncate(n);
        d[32..36].copy_from_slice(&(n as u32).to_le_bytes());
        if n >= 116 {
            d[112..116].copy_from_slice(&(n as u32).to_le_bytes());
        }
        dexes.push(d);
    }
    let mut empty = dex_build(&[], &[], &[]);
    for at in [0x3c, 0x44, 0x64] {
        empty[at..at + 4].copy_from_slice(&0u32.to_le_bytes());
    }
    dexes.push(empty.clone());
    empty[0x3c] = 0x71;
    dexes.push(empty.clone());
    empty[0x64] = 0xff;
    dexes.push(empty);
    for off in [0x70u32, 0x71, 0x98, 0x99] {
        let mut d = fixture.clone();
        d[0x70..0x74].copy_from_slice(&off.to_le_bytes());
        dexes.push(d);
    }
    dex_list_table(&dexes, "a", "p.N0");

    // Several classes: distinct, repeated through a type, a string or equal
    // text, out-of-range indices at each position, and names whose hashes
    // share the last slot so probing wraps to the start.
    let mut dexes = Vec::new();
    let named = |n: usize, names: &dyn Fn(usize) -> String| -> Vec<Vec<u8>> {
        (0..n).map(|i| descriptor(format!("L{};", names(i).replace('.', "/")).as_bytes(), 0)).collect()
    };
    for n in [1usize, 2, 3, 4, 7, 8, 15, 16] {
        let strings = named(n, &dex_name);
        let ids: Vec<u32> = (0..n as u32).collect();
        dexes.push(dex_build(&strings, &ids, &ids));
        let rev: Vec<u32> = ids.iter().rev().copied().collect();
        dexes.push(dex_build(&strings, &ids, &rev));
        dexes.push(dex_build(&strings, &rev, &ids));
        if n > 1 {
            for k in [0, n / 2, n - 2] {
                let mut dup = ids.clone();
                dup[n - 1] = ids[k];
                dexes.push(dex_build(&strings, &ids, &dup));
                dexes.push(dex_build(&strings, &dup, &ids));
                let mut same = strings.clone();
                same[n - 1] = strings[k].clone();
                dexes.push(dex_build(&same, &ids, &ids));
            }
        }
        if n > 2 {
            let mut bad = ids.clone();
            bad[1] = n as u32;
            dexes.push(dex_build(&strings, &bad, &rev));
        }
        for k in [0, n - 1] {
            let mut bad = ids.clone();
            bad[k] = n as u32;
            dexes.push(dex_build(&strings, &ids, &bad));
            dexes.push(dex_build(&strings, &bad, &ids));
            let mut d = dex_build(&strings, &ids, &ids);
            let at = 0x70 + 4 * k;
            let end = d.len() as u32;
            d[at..at + 4].copy_from_slice(&end.to_le_bytes());
            dexes.push(d);
            let mut d = dex_build(&strings, &ids, &ids);
            d[at..at + 4].copy_from_slice(&0x6fu32.to_le_bytes());
            dexes.push(d);
            let mut s2 = strings.clone();
            s2[k] = descriptor(b"La.b;", 0);
            dexes.push(dex_build(&s2, &ids, &ids));
        }
    }
    for n in [2usize, 3, 4, 5] {
        let cap = 2 * n as u32 + 1;
        let mut names = Vec::new();
        let mut i = 0;
        while names.len() < n {
            let s = dex_name(i);
            if fnv(&s) % cap == cap - 1 {
                names.push(s);
            }
            i += 1;
        }
        let strings: Vec<Vec<u8>> = names.iter().map(|s| descriptor(format!("L{};", s.replace('.', "/")).as_bytes(), 0)).collect();
        let ids: Vec<u32> = (0..n as u32).collect();
        let mut wrap = vec![dex_build(&strings, &ids, &ids)];
        let mut dup = ids.clone();
        dup[n - 1] = 0;
        wrap.push(dex_build(&strings, &ids, &dup));
        dup[n - 1] = n as u32 - 2;
        wrap.push(dex_build(&strings, &ids, &dup));
        // The same files with exactly 2n+1 slots: a probe past the last
        // slot must wrap to the first.
        for d in &wrap {
            for target in [names[0].as_str(), "x"] {
                let code = match game_ref::defines_checked(d, target) {
                    Ok(true) => 0,
                    Ok(false) => 28,
                    Err(text) => dex_code(&text),
                };
                emit("dex", d, format!("var buffer: FixedArray[u8,1024]=fixed_new()|var slots: FixedArray[u32,{cap}]=fixed_new()|var info: FixedArray[u32,5]=fixed_new()|return at_defines(dex: s,target: b\"{target}\",edit buffer: buffer.as_mut_slice(),edit slots: slots.as_mut_slice(),edit info: info.as_mut_slice())=={code}"));
            }
        }
        dexes.extend(wrap);
    }
    dex_list_table(&dexes, "p.N0", "p.N5");
}

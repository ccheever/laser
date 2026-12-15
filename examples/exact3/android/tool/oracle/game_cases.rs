fn case(data: &[u8], save: bool) {
    let result = measure(data);
    assert_eq!(result, mixed::measure(data));
    if !save {
        return;
    }
    let mut tail = String::new();
    let code = match result {
        Ok((s, lib, [a, b])) => {
            let offset = |v: &[u8]| (v.as_ptr() as usize - data.as_ptr() as usize) as u64;
            for (i, n) in [
                s.apk,
                s.library,
                s.dex,
                s.resources,
                s.shaders[0],
                s.shaders[1],
                s.signature,
                s.zip_overhead,
                offset(lib),
                offset(a),
                offset(b),
            ]
            .into_iter()
            .enumerate()
            {
                tail += &format!(" and sizes[{i}]=={n}");
            }
            0
        }
        Err(e) if e.starts_with("game APK ZIP") => 1,
        Err(e) if e.starts_with("game APK signature") => 2,
        Err(e) if e.starts_with("duplicate") => 3,
        Err(e) if e.starts_with("unexpected") => 4,
        Err(e) if e.contains("must be stored") => 5,
        Err(e) if e.starts_with("classes.dex") => 6,
        Err(e) if e.starts_with(LIBRARY) => 7,
        Err(e) if e.contains("baked Vulkan") => 8,
        Err(e) if e.starts_with("the game APK has no") => 9,
        Err(e) => panic!("{e}"),
    };
    emit("game",data,format!("var slots: FixedArray[u32,64]=fixed_new()|var buf: FixedArray[u8,256]=fixed_new()|var sizes: FixedArray[u64,11]=fixed_new()|var p: FixedArray[u32,8]=fixed_new()|return at_game(data: s,edit buffer: buf.as_mut_slice(),edit slots: slots.as_mut_slice(),edit totals: sizes.as_mut_slice(),edit detail: p.as_mut_slice())=={code}{tail}"))
}
pub fn cases() {
    use packages::*;
    let mut bytes = package("", &[]);
    case(&bytes, true);
    case(&[], true);
    for name in [
        "classes.dex",
        "AndroidManifest.xml",
        "resources.arsc",
        LIBRARY,
        DRIFT,
        GREYBOX,
    ] {
        case(&package(name, &[]), true);
        case(&stored_package("", &[], name), true);
    }
    for name in [DRIFT, GREYBOX, LIBRARY, "classes.dex"] {
        case(&package("", &[(name, b"")]), true)
    }
    case(&package("", &[(LIBRARY, &fixture_elf(4096))]), true);
    case(
        &package("", &[("classes.dex", &dex("other.Activity"))]),
        true,
    );
    let mut duplicate = dex(ACTIVITY);
    duplicate.splice(0x98..0x98, [0; 32]);
    let n = duplicate.len() as u32;
    duplicate[32..36].copy_from_slice(&n.to_le_bytes());
    duplicate[96] = 2;
    duplicate[112] = 0xb8;
    case(&package("", &[("classes.dex", &duplicate)]), true);
    for name in ["hello", "AndroidManifest.xml"] {
        let entries = [
            ("AndroidManifest.xml", &b"a"[..], 0),
            (name, b"b", 0),
            ("resources.arsc", b"c", 0),
        ];
        case(&zip(&entries, true, None), true);
    }
    let mut state = 127u64;
    let mut total = 0;
    for _ in 0..1000000 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let i = (state >> 32) as usize % bytes.len();
        bytes[i] ^= state as u8;
        case(&bytes, false);
        bytes[i] ^= state as u8;
        total += 1;
    }
    eprintln!("COUNT game {total}");
}

// Table vectors for at_game, at_shader and at_signer (oracle/game_table.lsrk).
fn elf_code(why: &str) -> u8 {
    if why.starts_with("native library must be an ELF") {
        1
    } else if why.starts_with("native library has no") {
        2
    } else {
        3 + why["PT_LOAD #".len()..].split(' ').next().unwrap().parse::<u8>().unwrap()
    }
}

// Offset and length of the classes.dex payload, found as measure finds it.
fn dex_payload(data: &[u8]) -> (u32, u32) {
    let (end, mut index, count) = directory(data).unwrap();
    let limit = index - signature(data, index).unwrap();
    for _ in 0..count {
        let (e, length) = entry(data, limit, &data[index..end]).unwrap();
        index += length;
        if e.name == "classes.dex" {
            return ((e.data.as_ptr() as usize - data.as_ptr() as usize) as u32, e.data.len() as u32);
        }
    }
    unreachable!()
}

fn game_answer(data: &[u8]) -> Vec<u8> {
    let result = measure(data);
    assert_eq!(result, mixed::measure(data), "{data:?}");
    let mut r = Vec::new();
    let e = match result {
        Ok((s, lib, [a, b])) => {
            r.push(0);
            let offset = |v: &[u8]| (v.as_ptr() as usize - data.as_ptr() as usize) as u64;
            for n in [s.apk, s.library, s.dex, s.resources, s.shaders[0], s.shaders[1], s.signature, s.zip_overhead,
                offset(lib), offset(a), offset(b)] {
                r.extend_from_slice(&n.to_le_bytes());
            }
            return r;
        }
        Err(e) => e,
    };
    let named = |r: &mut Vec<u8>, code: u8, name: &str| {
        r.push(code);
        r.push(name.len() as u8);
        r.extend_from_slice(name.as_bytes());
    };
    let defines = format!("classes.dex is not a DEX file that defines {ACTIVITY}");
    if e.starts_with("game APK ZIP") {
        r.push(1);
    } else if e.starts_with("game APK signature") {
        r.push(2);
    } else if let Some(name) = e.strip_prefix("duplicate game APK entry ") {
        named(&mut r, 3, name);
    } else if let Some(name) = e.strip_prefix("unexpected game APK entry ").and_then(|s| s.strip_suffix("; rebuild the game APK")) {
        named(&mut r, 4, name);
    } else if let Some(name) = e.strip_suffix(" must be stored; pack it with zip -0") {
        named(&mut r, 5, name);
    } else if let Some(reason) = e.strip_suffix("; compile the shell's Activity into it").and_then(|s| s.strip_prefix(&defines)) {
        r.push(6);
        if reason.is_empty() {
            r.push(28);
            r.extend([0u8; 24]);
        } else {
            let reason = reason.strip_prefix(" (").unwrap().strip_suffix(')').unwrap();
            let code = dex_code(reason);
            r.push(code);
            for v in dex_args(code, reason) {
                r.extend_from_slice(&v.to_le_bytes());
            }
        }
        let (at, len) = dex_payload(data);
        r.extend_from_slice(&at.to_le_bytes());
        r.extend_from_slice(&len.to_le_bytes());
    } else if let Some(why) = e.strip_prefix(&format!("{LIBRARY}: ")) {
        r.push(7);
        r.push(elf_code(why));
    } else if let Some(name) = e.strip_suffix(" is not a baked Vulkan bundle (a shader key table, then a Vulkan manifest); rebake it") {
        named(&mut r, 8, name);
    } else if let Some(name) = e.strip_prefix("the game APK has no ").and_then(|s| s.strip_suffix("; rebuild the game APK")) {
        r.push(9);
        let all = ["", "AndroidManifest.xml", "resources.arsc", "classes.dex", LIBRARY, SHADERS[0], SHADERS[1]];
        r.push(all.iter().position(|n| *n == name).unwrap() as u8);
    } else {
        panic!("{e}");
    }
    r
}

fn game_list_table(archives: &[Vec<u8>]) {
    let mut table = String::new();
    let mut records = 0;
    for (i, d) in archives.iter().enumerate() {
        assert!(d.len() <= 4096);
        let mut r = (d.len() as u16).to_le_bytes().to_vec();
        r.extend_from_slice(d);
        r.extend(game_answer(d));
        table.push_str(&hex(&r));
        records += 1;
        if records == 8 || i + 1 == archives.len() {
            emit("game", b"", format!("return tv_game_list(t: b\"{table}\",records: {records})"));
            (table, records) = (String::new(), 0);
        }
    }
}

// Rewrite the stored sizes of entry `name` in both headers.
fn resize_entry(apk: &[u8], name: &str, size: u32) -> Vec<u8> {
    let mut d = apk.to_vec();
    let (end, mut index, count) = directory(&d).unwrap();
    for _ in 0..count {
        let names = u16::from_le_bytes([d[index + 28], d[index + 29]]) as usize;
        let local = u32::from_le_bytes(d[index + 42..index + 46].try_into().unwrap()) as usize;
        if &d[index + 46..index + 46 + names] == name.as_bytes() {
            for at in [index + 20, index + 24, local + 18, local + 22] {
                d[at..at + 4].copy_from_slice(&size.to_le_bytes());
            }
        }
        index += 46 + names;
        assert!(index <= end);
    }
    d
}

pub fn tables() {
    use packages::*;
    let base = package("", &[]);
    let drift = bundle(b"drift");
    let names = ["AndroidManifest.xml", "resources.arsc", "classes.dex", LIBRARY, DRIFT, GREYBOX];
    let mut archives = vec![base.clone()];
    // Each entry repeated, renamed, deflated, emptied, or missing.
    for name in names {
        archives.push(package(name, &[]));
        archives.push(stored_package("", &[], name));
        archives.push(package("", &[(name, b"")]));
        let mut entries: Vec<(&str, &[u8], u16)> = names.iter().map(|n| (*n, &b"x"[..], 0)).collect();
        entries.retain(|(n, _, _)| *n != name);
        entries.push((name, b"x", 0));
        entries.push((name, b"y", 0));
        archives.push(zip(&entries, true, None));
        let mut renamed = names.to_vec();
        let other = format!("{name}x");
        let pos = renamed.iter().position(|n| *n == name).unwrap();
        renamed[pos] = &other;
        let entries: Vec<(&str, &[u8], u16)> = renamed.iter().map(|n| (*n, &b"x"[..], 0)).collect();
        archives.push(zip(&entries, true, None));
    }
    // DEX payloads that fail in different ways inside the archive.
    let fixture = dex(ACTIVITY);
    for (at, v) in [(0usize, 0u8), (4, b'9'), (36, 0x71), (32, 0), (40, 0), (56, 0xff), (64, 0xff), (96, 0xff), (100, 0xff), (0x70, 0x10), (0x98, 0x7f), (0x99, b'X')] {
        let mut d = fixture.clone();
        d[at] = v;
        archives.push(package("", &[("classes.dex", &d)]));
    }
    archives.push(package("", &[("classes.dex", &dex("other.Activity"))]));
    // Libraries and bundles that fail.
    let mut lib = fixture_elf(16384);
    lib[0] = 0;
    archives.push(package("", &[(LIBRARY, &lib)]));
    archives.push(package("", &[(LIBRARY, &fixture_elf(4096))]));
    let mut bad = drift.clone();
    bad[8] = 0;
    archives.push(package("", &[(DRIFT, &bad)]));
    archives.push(package("", &[(GREYBOX, &bad)]));
    // Two and seven entries, unsigned, trailing directory bytes.
    let pairs: Vec<(&str, &[u8], u16)> = names[..2].iter().map(|n| (*n, &b"x"[..], 0)).collect();
    archives.push(zip(&pairs, true, None));
    let mut seven: Vec<(&str, &[u8], u16)> = names.iter().map(|n| (*n, &b"x"[..], 0)).collect();
    seven.push(("extra", b"x", 0));
    archives.push(zip(&seven, true, None));
    let entries: Vec<(&str, &[u8], u16)> = names.iter().map(|n| (*n, &b"x"[..], 0)).collect();
    archives.push(zip(&entries, false, None));
    // An entry whose stored size reaches into later entries, the signature
    // block or the directory, so payloads overlap or pass the limit.
    let (_, cd, _) = directory(&base).unwrap();
    let block = signature(&base, cd).unwrap();
    for name in names {
        for size in [cd - block - 100, cd - block - 60, cd - block - 31, cd - block, cd - block + 1, cd] {
            archives.push(resize_entry(&base, name, size as u32));
        }
    }
    // The base rebuilt, then with its last central record replaced by one of
    // exactly 46 bytes (an empty name) or 47 bytes.
    let (good_lib, grey) = (fixture_elf(16384), bundle(b"grey box"));
    let mut full: Vec<(&str, &[u8], u16)> = vec![
        ("AndroidManifest.xml", b"manifest", 0),
        ("resources.arsc", b"resource table", 0),
        ("classes.dex", &fixture, 0),
        (LIBRARY, &good_lib, 0),
        (DRIFT, &drift, 0),
        (GREYBOX, &grey, 0),
    ];
    archives.push(zip(&full, true, None));
    full[5] = ("", b"x", 0);
    archives.push(zip(&full, true, None));
    full[5] = ("a", b"x", 0);
    archives.push(zip(&full, true, None));
    // Flag and version bits next to the data-descriptor bit, set in both headers.
    let local = u32::from_le_bytes(base[cd + 42..cd + 46].try_into().unwrap()) as usize;
    for (central, local_at, v) in [(cd + 7, local + 5, 8u8), (cd + 8, local + 6, 2), (cd + 8, local + 6, 4), (cd + 9, local + 7, 8)] {
        let mut d = base.clone();
        d[central] = v;
        d[local_at] = v;
        archives.push(d.clone());
        d[local_at] = 0;
        archives.push(d);
    }
    // Bytes between the last central record and the footer, counted in the
    // directory size.
    let footer = base.len() - 22;
    assert_eq!(&base[footer..footer + 4], b"PK\x05\x06");
    for extra in [1usize, 4, 46] {
        let mut d = base[..footer].to_vec();
        d.extend(std::iter::repeat(0).take(extra));
        d.extend_from_slice(&base[footer..]);
        let at = d.len() - 22 + 12;
        let size = u32::from_le_bytes(d[at..at + 4].try_into().unwrap()) + extra as u32;
        d[at..at + 4].copy_from_slice(&size.to_le_bytes());
        archives.push(d);
    }
    // Entries grown by exactly the ZIP overhead, so the parts sum to the
    // file length (or one byte more).
    let overhead = measure(&base).unwrap().0.zip_overhead;
    let (end, start, count) = directory(&base).unwrap();
    let mut index = start;
    for _ in 0..count {
        let n = u16::from_le_bytes([base[index + 28], base[index + 29]]) as usize;
        let name = std::str::from_utf8(&base[index + 46..index + 46 + n]).unwrap().to_string();
        let old = u32::from_le_bytes(base[index + 20..index + 24].try_into().unwrap()) as u64;
        for grow in [overhead, overhead + 1] {
            archives.push(resize_entry(&base, &name, (old + grow) as u32));
        }
        index += 46 + n;
    }
    assert!(index <= end);
    game_list_table(&archives);

    // The central directory and footer, flipped twelve ways.
    let mut table = String::new();
    let mut records = 0;
    let positions: Vec<usize> = (cd..cd + 46).chain(base.len() - 22 - 46 - GREYBOX.len()..base.len()).collect();
    for (n, &j) in positions.iter().enumerate() {
        for f in FLIPS {
            let mut d = base.clone();
            d[j] ^= f;
            let mut r = (j as u16).to_le_bytes().to_vec();
            r.push(f);
            r.extend(game_answer(&d));
            table.push_str(&hex(&r));
            records += 1;
            if records == 40 || (n + 1 == positions.len() && f == FLIPS[FLIPS.len() - 1]) {
                emit("game", &base, format!("return tv_game_flips(s:,t: b\"{table}\",records: {records})"));
                (table, records) = (String::new(), 0);
            }
        }
    }

    // Shader bundles: every prefix, every byte flipped, and each length
    // field set around its limits.
    let ok = |b: &[u8]| {
        let rust = shader_bundle(DRIFT, b).is_ok();
        assert_eq!(shader_bundle(DRIFT, b), adapted::shader_bundle(DRIFT, b));
        rust as u8
    };
    let mut table = String::new();
    let mut records = 0;
    let mut cases: Vec<(usize, usize, u8)> = (0..=drift.len()).map(|n| (n, 0, 0)).collect();
    for j in 0..drift.len() {
        for f in FLIPS {
            cases.push((drift.len(), j, f));
        }
    }
    for (i, &(len, j, f)) in cases.iter().enumerate() {
        let mut d = drift.clone();
        d[j] ^= f;
        let mut r = (len as u16).to_le_bytes().to_vec();
        r.extend_from_slice(&(j as u16).to_le_bytes());
        r.push(f);
        r.push(ok(&d[..len]));
        table.push_str(&hex(&r));
        records += 1;
        if records == 4 * CHUNK || i + 1 == cases.len() {
            emit("game", &drift, format!("return tv_shader_flips(s:,t: b\"{table}\",records: {records})"));
            (table, records) = (String::new(), 0);
        }
    }
    // Field offsets in fixtures::bundle: rows 8, name length 12, words 20,
    // abi width 80, entries 94; the body follows at 102.
    let mut list: Vec<Vec<u8>> = Vec::new();
    for (at, wide) in [(8usize, false), (12, false), (20, false), (80, true), (94, true)] {
        for extra in [0usize, 3, 4, 5, 8, 9, 40, 44] {
            let mut grown = drift.clone();
            grown.extend(std::iter::repeat(0x5a).take(extra));
            let rest = (grown.len() - at - if wide { 8 } else { 4 }) as u64;
            let mut values = vec![0u64, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, u32::MAX as u64];
            for d in 0..=12u64 {
                values.extend([rest.saturating_sub(d), rest + d, (rest / 4).saturating_sub(d), rest / 4 + d]);
            }
            if wide {
                values.extend([u64::MAX, 1 << 32, (1 << 32) + 6]);
            }
            for v in values {
                let mut d = grown.clone();
                if wide {
                    d[at..at + 8].copy_from_slice(&v.to_le_bytes());
                } else {
                    d[at..at + 4].copy_from_slice(&(v as u32).to_le_bytes());
                }
                list.push(d);
            }
        }
    }
    list.sort();
    list.dedup();
    let mut table = String::new();
    let mut records = 0;
    for (i, d) in list.iter().enumerate() {
        let mut r = (d.len() as u16).to_le_bytes().to_vec();
        r.extend_from_slice(d);
        r.push(ok(d));
        table.push_str(&hex(&r));
        records += 1;
        if records == CHUNK || i + 1 == list.len() {
            emit("game", b"", format!("return tv_shader_list(t: b\"{table}\",records: {records})"));
            (table, records) = (String::new(), 0);
        }
    }
}

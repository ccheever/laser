// Keep the local and central headers consistent. A single byte flip trips
// the field comparison before the range calculation being tested here.
fn zip_extent_cases() {
    let archive = fixtures::archive(0, 16384, true);
    let (_, cd, _) = directory(&archive).unwrap();
    let limit = cd - signature(&archive, cd).unwrap();
    let start = 30 + half(&archive, 26) as usize + half(&archive, 28) as usize;
    let exact = (limit - start) as u32;
    for size in [
        0,
        exact,
        exact + 1,
        u32::MAX - start as u32,
        u32::MAX - start as u32 + 1,
        u32::MAX - 39,
        u32::MAX,
    ] {
        let mut data = archive.clone();
        for pos in [18, 22, cd + 20, cd + 24] {
            data[pos..pos + 4].copy_from_slice(&size.to_le_bytes());
        }
        let expected = entry(&data, limit, &data[cd..]).map(|(e, n)| (e.data.len(), n));
        let actual = adapted::entry(&data, limit, &data[cd..]).map(|(e, n)| (e.data.len(), n));
        assert_eq!(actual, expected, "stored size {size}");
        let answer = match expected {
            Some((len, next)) => format!("ok and row[4]=={len} and row[5]=={next}"),
            None => "not ok".to_string(),
        };
        emit("apk",&data,format!("var row: FixedArray[u32,6]=fixed_new()|let ok=at_entry(data: s,limit: {limit},central: s.tail({cd}),edit row: row.as_mut_slice())|return {answer}"));
        measure_case(&data, true, false, true);
    }
}

// at_measure_parts is also an entry of its own (the adapter calls it for
// APKs of 4 GiB and more), so its entry-count guard needs a vector on each
// side: Rust refuses a directory of 2 or 7 entries as malformed, while the
// entries themselves would read as missing (2) or unexpected (7).
fn parts_count_cases() {
    let elf = fixtures::elf(16384);
    let all: Vec<(&str, &[u8], u16)> = vec![
        ("AndroidManifest.xml", &b"manifest"[..], 0),
        ("resources.arsc", &b"resource table"[..], 0),
        ("classes.dex", &b"dex"[..], 0),
        ("assets/hello.plan", &b"plan"[..], 0),
        ("lib/arm64-v8a/libhello_android.so", &elf[..], 0),
        ("assets/delivery.json", &b"{}"[..], 0),
        ("extra/one", &b"x"[..], 0),
    ];
    for n in [2usize, 3, 6, 7] {
        let data = fixtures::zip(&all[..n], true, None);
        let expected = measure(&data, Product::Hello, true);
        assert_eq!(adapted::measure(&data, Product::Hello, true), expected, "{n} entries");
        let code = match &expected {
            Ok(_) => 0,
            Err(e) if e.starts_with("APK ZIP directory is malformed") => 1,
            Err(e) if e.starts_with("APK entries are missing") => 7,
            Err(e) => panic!("{e}"),
        };
        let end = data.len() - 22;
        let start = u32::from_le_bytes(data[end + 16..end + 20].try_into().unwrap()) as usize;
        emit("apk",&data,format!("var sizes: FixedArray[u64,7]=fixed_new()|var problem: FixedArray[u32,2]=fixed_new()|return at_measure_parts(data: s.take({start}),table: s.tail({start}).take({}),count: {n},hello: true,delivery: true,edit sizes: sizes.as_mut_slice(),edit problem: problem.as_mut_slice())=={code}",end-start));
    }
}

// Table vectors: one K test replays every record, so the committed corpus
// carries the byte-flip neighbourhood of each fixture and not only its
// centre. Records are ASCII hex so the literal stays two bytes per byte.
fn hex(v: &[u8]) -> String {
    v.iter().map(|b| format!("{b:02x}")).collect()
}
const FLIPS: [u8; 12] = [1, 2, 4, 8, 16, 32, 64, 128, 0xff, 0x7f, 0x80 | 3, 0x55];

fn measure_code(apk: &[u8], result: &Result<Sizes>) -> (u8, [u64; 7]) {
    let (code, mut sizes) = measure_code_only(result);
    // Codes 4 and 6 name an entry: record where that name sits in the
    // central directory so K's reported span can be compared byte for byte.
    if let (4 | 6, Err(e)) = (code, result) {
        let name = e.split_once(" entry ").unwrap().1.rsplit_once("; ").unwrap().0.as_bytes();
        let (_, cd, _) = directory_in_range(apk, 0, usize::MAX).unwrap();
        let off = (cd..=apk.len() - name.len()).find(|&i| &apk[i..i + name.len()] == name).unwrap();
        sizes = [off as u64, name.len() as u64, 0, 0, 0, 0, 0];
    }
    (code, sizes)
}
fn measure_code_only(result: &Result<Sizes>) -> (u8, [u64; 7]) {
    match result {
        Ok(s) => (0, [s.apk, s.library, s.dex, s.resources, s.plan, s.signature, s.zip_overhead]),
        Err(e) => {
            let reasons = [
                "APK ZIP directory", "APK signature", "APK ZIP data", "duplicate APK",
                "native library must be stored", "unexpected APK", "APK entries", "unused",
                "native library must be an ELF", "native library has no", "PT_LOAD #0", "PT_LOAD #1",
            ];
            ((reasons.iter().position(|r| e.starts_with(r)).unwrap() + 1) as u8, [0; 7])
        }
    }
}

fn apk_flip_table() {
    apk_flips(fixtures::archive(0, 16384, true));
    apk_flips(fixtures::archive(8, 16384, true));
}
fn apk_flips(base: Vec<u8>) {
    let (_, cd, _) = directory(&base).unwrap();
    let mut table = String::new();
    let mut records = 0;
    for j in (0..base.len()).filter(|&j| j < 64 || (j >= cd - 32 && j < cd + 64) || j >= base.len() - 22) {
        for x in FLIPS {
            let mut apk = base.clone();
            apk[j] ^= x;
            let mut r = Vec::new();
            r.extend_from_slice(&(j as u16).to_le_bytes());
            r.push(x);
            let d = directory_in_range(&apk, 1, 6);
            assert_eq!(d, adapted::directory_in_range(&apk, 1, 6));
            let (e0, s0, c0) = d.unwrap_or((0, 0, 0));
            r.push(d.is_some() as u8);
            r.extend_from_slice(&(e0 as u16).to_le_bytes());
            r.extend_from_slice(&(s0 as u32).to_le_bytes());
            r.push(c0 as u8);
            let g = signature(&apk, cd);
            assert_eq!(g, adapted::signature(&apk, cd));
            r.extend_from_slice(&(g.unwrap_or(0) as u16).to_le_bytes());
            let e = entry(&apk, cd, &apk[cd..]);
            let a = adapted::entry(&apk, cd, &apk[cd..]);
            assert_eq!(e.as_ref().map(|(x, n)| (x.name, x.method, x.uncompressed_len, x.data, *n)),
                a.as_ref().map(|(x, n)| (x.name, x.method, x.uncompressed_len, x.data, *n)));
            r.push(e.is_some() as u8);
            let (names, method, plain, start, size, next) = match &e {
                Some((x, n)) => (x.name.len(), x.method, x.uncompressed_len,
                    x.data.as_ptr() as usize - apk.as_ptr() as usize, x.data.len(), *n),
                None => (0, 0, 0, 0, 0, 0),
            };
            r.extend_from_slice(&(names as u16).to_le_bytes());
            r.extend_from_slice(&method.to_le_bytes());
            r.extend_from_slice(&(plain as u32).to_le_bytes());
            r.extend_from_slice(&(start as u32).to_le_bytes());
            r.extend_from_slice(&(size as u32).to_le_bytes());
            r.extend_from_slice(&(next as u16).to_le_bytes());
            for (hello, delivery) in [(true, false), (false, false), (true, true)] {
                let product = if hello { Product::Hello } else { Product::Reference };
                let m = measure(&apk, product, delivery);
                assert_eq!(m, adapted::measure(&apk, product, delivery));
                let (code, sizes) = measure_code(&apk, &m);
                r.push(code);
                for s in sizes {
                    r.extend_from_slice(&(s as u32).to_le_bytes());
                }
            }
            assert_eq!(r.len(), APK_RECORD);
            table.push_str(&hex(&r));
            records += 1;
            if records == CHUNK {
                emit("apk", &base, format!("return tv_apk_flips(s:,t: b\"{table}\",cd: {cd},records: {records})"));
                (table, records) = (String::new(), 0);
            }
        }
    }
    if records > 0 {
        emit("apk", &base, format!("return tv_apk_flips(s:,t: b\"{table}\",cd: {cd},records: {records})"));
    }
}
// Records per K test, so the Pilot replays each within its default fuel.
const CHUNK: usize = 120;
const APK_RECORD: usize = 2 + 1 + 1 + 2 + 4 + 1 + 2 + 1 + 2 + 2 + 4 + 4 + 4 + 2 + 3 * 29;

fn elf_flip_table() {
    let base = fixtures::elf(16384);
    let mut table = String::new();
    let mut records = 0;
    for j in 0..base.len() {
        for x in FLIPS {
            let mut bin = base.clone();
            bin[j] ^= x;
            let rust = elf(&bin);
            assert_eq!(rust, adapted::elf(&bin));
            let code = match &rust {
                Ok(()) => 0u8,
                Err(e) if e.starts_with("native library must be an ELF") => 1,
                Err(e) if e.starts_with("native library has no") => 2,
                Err(e) => 3 + e["PT_LOAD #".len()..].split(' ').next().unwrap().parse::<u8>().unwrap(),
            };
            table.push_str(&hex(&[j as u8, x, code]));
            records += 1;
            if records == 4 * CHUNK {
                emit("apk", &base, format!("return tv_elf_flips(s:,t: b\"{table}\",records: {records})"));
                (table, records) = (String::new(), 0);
            }
        }
    }
    if records > 0 {
        emit("apk", &base, format!("return tv_elf_flips(s:,t: b\"{table}\",records: {records})"));
    }
}

// The signature block's length word on both sides of each bound.
fn signature_length_cases() {
    let base = fixtures::archive(0, 16384, true);
    let (_, cd, _) = directory(&base).unwrap();
    for n in [23u64, 24, 25, cd as u64 - 9, cd as u64 - 8, cd as u64 - 7, (1 << 32) + 24, u64::MAX] {
        let mut apk = base.clone();
        apk[cd - 24..cd - 16].copy_from_slice(&n.to_le_bytes());
        let rust = signature(&apk, cd);
        assert_eq!(rust, adapted::signature(&apk, cd), "{n}");
        emit("apk", &apk, format!("return at_signature(data: s,directory: {cd})=={}", rust.unwrap_or(0)));
        // The start word agrees with the footer word, as a valid block has.
        // For n = u64::MAX the sum wraps to 7, which writes the word 7 bytes
        // below the directory, over the footer: one more refused block. The
        // wrap is spelled out so the oracle answers alike with overflow checks.
        if let Some(start) = (cd as u64).checked_sub(n.wrapping_add(8)) {
            let start = start as usize;
            apk[start..start + 8].copy_from_slice(&n.to_le_bytes());
            let rust = signature(&apk, cd);
            assert_eq!(rust, adapted::signature(&apk, cd), "{n}");
            emit("apk", &apk, format!("return at_signature(data: s,directory: {cd})=={}", rust.unwrap_or(0)));
        }
    }
}

// Both footer count fields agree, on each side of the range.
fn directory_count_cases() {
    let base = fixtures::archive(0, 16384, true);
    let end = base.len() - 22;
    for c in 0u16..=8 {
        let mut apk = base.clone();
        apk[end + 8..end + 10].copy_from_slice(&c.to_le_bytes());
        apk[end + 10..end + 12].copy_from_slice(&c.to_le_bytes());
        for (low, high) in [(1, 6), (3, 6), (5, 5)] {
            let rust = directory_in_range(&apk, low, high);
            assert_eq!(rust, adapted::directory_in_range(&apk, low, high));
            let answer = match rust {
                Some((e, s, n)) => format!("ok and row[0]=={e} and row[1]=={s} and row[2]=={n}"),
                None => "not ok".into(),
            };
            emit("apk", &apk, format!("var row: FixedArray[u32,3]=fixed_new()|let ok=at_directory(data: s,low: {low},high: {high},edit row: row.as_mut_slice())|return {answer}"));
        }
    }
}

fn entry_answer(apk: &[u8], limit: usize, cd: usize) -> String {
    let rust = entry(apk, limit, &apk[cd..]);
    let mixed = adapted::entry(apk, limit, &apk[cd..]);
    assert_eq!(rust.as_ref().map(|(e, n)| (e.name, e.method, e.uncompressed_len, e.data, *n)),
        mixed.as_ref().map(|(e, n)| (e.name, e.method, e.uncompressed_len, e.data, *n)));
    match rust {
        Some((e, n)) => format!("ok and row[0]=={} and row[1]=={} and row[2]=={} and row[3]=={} and row[4]=={} and row[5]=={n}",
            e.name.len(), e.method, e.uncompressed_len, e.data.as_ptr() as usize - apk.as_ptr() as usize, e.data.len()),
        None => "not ok".into(),
    }
}

// The first entry's local offset near the payload limit, and fields edited
// in both headers at once so the header comparison passes.
fn entry_field_cases() {
    let base = fixtures::archive(0, 16384, true);
    let (_, cd, _) = directory(&base).unwrap();
    let limit = cd - signature(&base, cd).unwrap();
    let mut cases: Vec<Vec<u8>> = Vec::new();
    for pos in [0, 1, limit - 31, limit - 30, limit - 29, limit - 1, limit, limit + 1] {
        let mut apk = base.clone();
        apk[cd + 42..cd + 46].copy_from_slice(&(pos as u32).to_le_bytes());
        cases.push(apk);
    }
    // Local at 6 and 8, central at 8 and 10.
    for flags in [1u16, 2, 8, 9, 0x800] {
        let mut apk = base.clone();
        apk[6..8].copy_from_slice(&flags.to_le_bytes());
        apk[cd + 8..cd + 10].copy_from_slice(&flags.to_le_bytes());
        cases.push(apk);
    }
    for method in [1u16, 8, 9, 12, 0x100] {
        let mut apk = base.clone();
        apk[8..10].copy_from_slice(&method.to_le_bytes());
        apk[cd + 10..cd + 12].copy_from_slice(&method.to_le_bytes());
        cases.push(apk.clone());
        // A deflated entry whose sizes differ is allowed; a stored one is not.
        for plain in [7u32, 9, 0x0100_0008] {
            let mut apk = apk.clone();
            apk[22..26].copy_from_slice(&plain.to_le_bytes());
            apk[cd + 24..cd + 28].copy_from_slice(&plain.to_le_bytes());
            cases.push(apk);
        }
    }
    for plain in [7u32, 9, 0x0100_0008] {
        let mut apk = base.clone();
        apk[22..26].copy_from_slice(&plain.to_le_bytes());
        apk[cd + 24..cd + 28].copy_from_slice(&plain.to_le_bytes());
        cases.push(apk);
    }
    // A local extra field moves the payload start.
    for extra in [1u16, 2, 4, 8, 0x100] {
        let mut apk = base.clone();
        apk[28..30].copy_from_slice(&extra.to_le_bytes());
        cases.push(apk);
    }
    for apk in cases {
        let answer = entry_answer(&apk, limit, cd);
        emit("apk", &apk, format!("var row: FixedArray[u32,6]=fixed_new()|let ok=at_entry(data: s,limit: {limit},central: s.tail({cd}),edit row: row.as_mut_slice())|return {answer}"));
        measure_case(&apk, true, false, true);
        measure_case(&apk, false, false, true);
    }
}

// Archives assembled from chosen entries: each exercises one accounting rule.
fn apk_matrix_cases() {
    let elf = fixtures::elf(16384);
    let m = ("AndroidManifest.xml", &b"manifest"[..], 0u16);
    let r = ("resources.arsc", &b"resource table"[..], 0);
    let r8 = ("resources.arsc", &b"resource table"[..], 8);
    let d = ("classes.dex", &b"dex"[..], 0);
    let d0 = ("classes.dex", &b""[..], 0);
    let p = ("assets/hello.plan", &b"plan"[..], 0);
    let p0 = ("assets/hello.plan", &b""[..], 0);
    let l = ("lib/arm64-v8a/libhello_android.so", &elf[..], 0);
    let l8 = ("lib/arm64-v8a/libhello_android.so", &elf[..], 8);
    let j = ("assets/delivery.json", &b"{}"[..], 0);
    let x = ("extra/one", &b"x"[..], 0);
    let e = ("", &b"x"[..], 0);
    let sets: Vec<Vec<(&str, &[u8], u16)>> = vec![
        vec![m, r, d, p, l], vec![m, r, d, p, l, j], vec![m, r, d, p, l, x], vec![m, r, d, p, x, j],
        vec![m, r, d, p], vec![m, r, d, l], vec![m, r, d, p0, l], vec![m, r, d0, p, l], vec![m, r8, d, p, l],
        vec![m, r, d, p, l8], vec![m, r, d], vec![m, r, d, j], vec![m, r, d, p], vec![m, r, d, x],
        vec![m, r, d, e], vec![m, r, d, p, l, e], vec![m, m, d, p, l], vec![m, r, d, d], vec![r, d, p, l, j],
        vec![m, d, p, l, j], vec![m, r, p, l, j], vec![j, m, r, d, p, l], vec![m, r, d, j, j],
    ];
    for set in &sets {
        let apk = fixtures::zip(set, true, None);
        for (hello, delivery) in [(true, false), (true, true), (false, false), (false, true)] {
            measure_case(&apk, hello, delivery, true);
        }
        // Junk between the last central record and the footer.
        let mut padded = apk.clone();
        let end = padded.len() - 22;
        padded.splice(end..end, [0u8; 3]);
        let size = u32::from_le_bytes(padded[end + 3 + 12..end + 3 + 16].try_into().unwrap()) + 3;
        padded[end + 3 + 12..end + 3 + 16].copy_from_slice(&size.to_le_bytes());
        measure_case(&padded, true, true, true);
    }
}

// ELF headers and one PT_LOAD at the edges Rust checks.
fn elf_edge_cases() {
    let base = fixtures::elf(16384);
    let mut cases = Vec::new();
    let mut short = base[..63].to_vec();
    short[32..40].copy_from_slice(&0u64.to_le_bytes());
    short[56..58].copy_from_slice(&0u16.to_le_bytes());
    cases.push(short.clone());
    short.push(0);
    cases.push(short);
    let ph = u64::from_le_bytes(base[32..40].try_into().unwrap()) as usize;
    let len = base.len() as u64;
    for (offset, file, mem) in [(len, 0, 0), (len, 1, 1), (len - 1, 1, 1), (len - 1, 2, 2), (0, len, len), (0, len + 1, len + 1),
        (0, 5, 5), (0, 5, 4), (0, 4, 5), (16384, 0, 0), (u64::MAX, 1, 1)] {
        let mut bin = base.clone();
        bin[ph + 8..ph + 16].copy_from_slice(&offset.to_le_bytes());
        bin[ph + 16..ph + 24].copy_from_slice(&offset.to_le_bytes());
        bin[ph + 32..ph + 40].copy_from_slice(&file.to_le_bytes());
        bin[ph + 40..ph + 48].copy_from_slice(&mem.to_le_bytes());
        cases.push(bin);
    }
    for bin in cases {
        let rust = elf(&bin);
        assert_eq!(rust, adapted::elf(&bin));
        let code = match &rust {
            Ok(()) => 0u32,
            Err(e) if e.starts_with("native library must be an ELF") => 1,
            Err(e) if e.starts_with("native library has no") => 2,
            Err(e) => 3 + e["PT_LOAD #".len()..].split(' ').next().unwrap().parse::<u32>().unwrap(),
        };
        emit("apk", &bin, format!("return at_elf(s)=={code}"));
    }
}

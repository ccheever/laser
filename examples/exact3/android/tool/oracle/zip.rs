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

fn measure_code(result: &Result<Sizes>) -> (u8, [u64; 7]) {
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
    let base = fixtures::archive(0, 16384, true);
    let (_, cd, _) = directory(&base).unwrap();
    let mut table = String::new();
    let mut records = 0;
    for j in (cd - 32..base.len()).filter(|&j| j < cd + 64 || j >= base.len() - 22) {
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
                let (code, sizes) = measure_code(&m);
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
        if let Some(start) = (cd as u64).checked_sub(n + 8) {
            let start = start as usize;
            apk[start..start + 8].copy_from_slice(&n.to_le_bytes());
            let rust = signature(&apk, cd);
            assert_eq!(rust, adapted::signature(&apk, cd), "{n}");
            emit("apk", &apk, format!("return at_signature(data: s,directory: {cd})=={}", rust.unwrap_or(0)));
        }
    }
}

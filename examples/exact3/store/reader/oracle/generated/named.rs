// Named directories and their pools of names and contents, read by Rust's
// read_numbered_directory and K's sr_directory.

/// A native file header: magic, version, kind, checksum of the first 12 bytes.
fn g_native_header(magic_ok: bool, version: u16, kind: u8) -> Vec<u8> {
    let mut b = vec![0x45, 0x78, 0x42, 0x53, 0x0D, 0x0A, 0x1A, 0x00];
    if !magic_ok { b[3] ^= 0x20; }
    b.extend(version.to_le_bytes());
    b.push(kind);
    b.push(0);
    let sum = g_crc(&b, 0x82f63b78);
    b.extend(sum.to_le_bytes());
    b
}

/// One content of the named-directory pool, and its kind for the class key.
fn g_named_content(r: &mut GRng) -> (u64, Vec<u8>) {
    let kind = r.below(9);
    let b = match kind {
        // Slots: a header in unit u of a file of some length.
        0 | 1 => {
            let u = r.below(8) as usize;
            let mut b = vec![0u8; u * UNIT];
            b.extend(g_native_header(r.chance(85), r.pick(&[1u16, 2, 3, 4, 5, 2, 3]), r.pick(&[1u8, 2])));
            let len = match r.below(5) { 0 => u * UNIT, 1 => u * UNIT + 15, 2 => u * UNIT + 16, 3 => (u + 1) * UNIT, _ => 7 * UNIT };
            b.resize(len, 0);
            b
        }
        2 => g_native_header(false, r.pick(&[2u16, 3, 4]), 2),
        3 => { let mut b = g_native_header(true, 2, 2); b.truncate(8 + r.below(8) as usize); b }
        4 => {
            let mut b = b"SQLite format 3\0".to_vec();
            b.resize(68, 0);
            if r.chance(70) { b.extend(b"EXST"); } else { b.extend(b"EXSU"); }
            let len = r.pick(&[71usize, 72, 72, 100]);
            b.resize(len, 0);
            b
        }
        5 => {
            // A selector, whole or with one field wrong under resealed sums
            // (kmutate on selector.lsrk): magic, version and kind, header
            // sum, the u32 at 48, a byte of 52..60, a zero store or a store
            // with one zero half. Each variant has its own class.
            let variant = r.below(12);
            let mut b = b"ExBS\r\n\x1a\0\x02\0\x04\0".to_vec();
            match variant {
                2 => b[r.below(8) as usize] ^= 1 << r.below(8),
                3 => b[8 + r.below(4) as usize] ^= 1 << r.below(8),
                _ => {}
            }
            b.extend(g_crc(&b, 0x82f63b78).to_le_bytes());
            if variant == 4 { b[12 + r.below(4) as usize] ^= 1 << r.below(8); }
            let x = r.next() as u128 | (r.next() as u128) << 64;
            b.extend(x.to_le_bytes());
            let store = match variant { 7 => 0, 8 => !x & !(u64::MAX as u128), 9 => !x & u64::MAX as u128, _ => !x };
            b.extend(store.to_le_bytes());
            b.push(2);
            b.resize(60, 0);
            match variant {
                5 => b[48 + r.below(4) as usize] ^= 1 << r.below(8),
                6 => b[52 + r.below(8) as usize] ^= 1 << r.below(8),
                _ => {}
            }
            b.extend(g_crc(&b, 0xedb88320).to_le_bytes());
            if variant == 1 { let i = r.below(64) as usize; b[i] ^= 1; }
            return (20 + variant, b);
        }
        6 => (0..r.below(40)).map(|_| r.next() as u8).collect(),
        7 => vec![],
        _ => { let mut b = g_native_header(true, r.pick(&[2u16, 4]), 2); b.resize(r.pick(&[16usize, 100, UNIT]), 0); b }
    };
    (kind, b)
}

/// One name of the named-directory pool, and its kind for the class key.
fn g_named_name(r: &mut GRng) -> (u64, String) {
    let hex: String = (0..32).map(|_| b"0123456789abcdef"[r.below(16) as usize] as char).collect();
    let kind = r.below(16);
    let name = match kind {
        0 => "selector".into(),
        1 => "selector.stage".into(),
        2 => "store.sqlite".into(),
        3 => "store.sqlite-new".into(),
        4 => r.pick(&["abcdefghijklmnop", "0000000000000007", "store.sqlite-ne", "store.sqlite-newx"]).into(),
        5 => format!("{hex}/0"),
        6 => format!("{hex}/l{}", r.pick(&[0u32, 5, 12, u32::MAX])),
        7 => format!("{hex}/{}", r.pick(&["l05", "l+5", "l", "x", "0/", "00", "l4294967296"])),
        8 => format!("{hex}.stage/{}", r.pick(&["0", "l7", "l07"])),
        9 => {
            let mut h = hex.into_bytes();
            let i = r.below(32) as usize;
            h[i] = r.pick(&[b'/', b':', b'`', b'g', b'A', b'@', b'F']);
            format!("{}/{}", String::from_utf8(h).unwrap(), r.pick(&["0", "l5"]))
        }
        10 => format!("{}/0", &hex[..31]),
        11 => format!("{hex}a/0"),
        12 => format!("{hex}.stag/0"),
        13 => r.pick(&["4294967295", "4294967296", "-3", "", "+", "0x5", "1e3", "٣"]).into(),
        14 => format!("{}", r.pick(&[2u32, 6, 7, 11, 100, 1000])),
        _ => format!("{}{}", r.pick(&["+", "0", "00", "+0"]), r.pick(&[1u32, 3, 5, 10])),
    };
    (kind, name)
}

/// Named directories: a numbered store under decimal names (canonical or
/// not, sometimes twice under names that parse to one number), with names
/// and contents from the pools above beside it. Rust's
/// read_numbered_directory and K's sr_directory read each one (AUDIT finding
/// 8; kmutate on directory.lsrk).
#[test]
fn generated_named_directories() {
    use crate::writer_tests as w;
    let count: u64 = std::env::var("GEN_NAMED").ok().and_then(|v| v.parse().ok()).unwrap_or(100000);
    let seed: u64 = std::env::var("GEN_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(0x5eed);
    let mut out = std::env::var("GEN_NAMED_OUT").ok().map(|p| std::fs::File::create(p).unwrap());
    let mut classes: BTreeMap<(u32, u64, u64), u64> = BTreeMap::new();
    let mut kept = 0u64;
    let mut differences: Vec<String> = Vec::new();
    for i in 0..count {
        let mut r = GRng(seed ^ 0x6E61_6D65_0000 ^ i.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..4 { r.next(); }
        // The numbered store, with file numbers that sort differently as text.
        let numbers = [3u32, 5, 9, 10, 12, 100];
        let run_n = r.pick(&numbers);
        let log_n = loop { let n = r.pick(&numbers); if n != run_n { break n; } };
        let mut log = w::Log::new(2, 2);
        for c in 0..r.below(3) { log.strict(&[(vec![b'k', b'0' + c as u8], Some(vec![c as u8; 3]))]); }
        let run = w::run(&[(b"ka".to_vec(), vec![1u8; 5]), (b"kz".to_vec(), vec![2u8; 4])], 1);
        let manifest = w::Manifest { generation: 2, epoch: 2, next: 101, runs: if r.chance(70) { vec![run.named(run_n)] } else { vec![] }, logs: vec![log_n], first: 2 };
        let other = w::Manifest { generation: 1, epoch: 0, next: 3, runs: vec![], logs: vec![], first: 1 };
        let mut files: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
        files.insert(0, manifest.slot());
        if r.chance(80) { files.insert(1, other.slot()); }
        if !manifest.runs.is_empty() { files.insert(run_n, run.bytes.clone()); }
        files.insert(log_n, log.bytes.clone());
        for _ in 0..r.below(3) { files.insert(r.pick(&[2u32, 6, 7, 11, 1000]), vec![r.next() as u8; r.below(20) as usize]); }
        let mut image: Image = BTreeMap::new();
        for (id, bytes) in &files {
            let name = match r.below(6) { 0 => format!("+{id}"), 1 => format!("0{id}"), _ => format!("{id}") };
            image.insert(name, bytes.clone());
            if r.chance(10) {
                let twin = r.pick(&["+", "0", "00", "+0"]);
                image.insert(format!("{twin}{id}"), vec![r.next() as u8; r.below(30) as usize]);
            }
        }
        let (mut nk, mut ck) = (99u64, 99u64);
        for _ in 0..r.below(4) {
            let (a, name) = g_named_name(&mut r);
            let (b, content) = g_named_content(&mut r);
            nk = a;
            ck = b;
            image.insert(name, content);
        }
        let rust = crate::read_numbered_directory(image.clone());
        let k = g_k(|| crate::adapter::numbered(image.clone()));
        match k {
            Ok(k) if k == rust => {
                let (code, bytes) = crate::kcheck::expected(&rust);
                let seen = classes.entry((code, nk, ck)).or_default();
                *seen += 1;
                let size: usize = image.iter().map(|(n, b)| n.len() + b.len()).sum();
                if let Some(out) = out.as_mut() {
                    if *seen <= 2 && size < 48_000 && kept < 5000 {
                        use std::io::Write;
                        for word in [code, bytes.len() as u32, image.len() as u32] { out.write_all(&word.to_le_bytes()).unwrap(); }
                        for (name, b) in &image {
                            out.write_all(&(name.len() as u32).to_le_bytes()).unwrap();
                            out.write_all(&(b.len() as u32).to_le_bytes()).unwrap();
                            out.write_all(name.as_bytes()).unwrap();
                            out.write_all(b).unwrap();
                        }
                        out.write_all(&bytes).unwrap();
                        kept += 1;
                    }
                }
            }
            k => {
                let text = format!("named directory {i} (seed {seed}): {:?}: Rust {} K {}", image.keys().collect::<Vec<_>>(), g_outcome(&rust), k.map(|o| g_outcome(&o)).unwrap_or_else(|e| format!("panic {e}")));
                if differences.len() < 30 { std::println!("{text}"); }
                differences.push(text);
            }
        }
    }
    let reached: std::collections::BTreeSet<_> = classes.keys().map(|c| c.0).collect();
    std::println!("named outcome classes reached: {reached:?}");
    std::println!("{kept} generated named cases written");
    assert!(differences.is_empty(), "{} differences; first: {}", differences.len(), differences[0]);
    std::println!("{count} generated named directories matched");
}

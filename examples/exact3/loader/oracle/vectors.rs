use exact_loader::exls::*;
fn literal(s: &[u8]) -> String {
    format!(
        "b\"{}\"",
        s.iter().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
fn main() {
    let source = include_str!(concat!(env!("RUST_TREE"), "/loader/src/exls.rs"));
    manifests(source);
    let abc = source
        .split("let d = sha256_bytes(b\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    let mut random = 0x1240002u64;
    let mut samples = vec![abc.as_bytes().to_vec()];
    for n in [0, 1, 55, 56, 63, 64, 65, 119, 120, 128, 257] {
        samples.push(
            (0..n)
                .map(|_| {
                    random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
                    (random >> 48) as u8
                })
                .collect(),
        );
    }
    for (i, s) in samples.iter().enumerate() {
        let prefix = u64::from_le_bytes(sha256_prefix_8(s));
        println!("pub fn test_loader_digest_{i}() -> bool:\n\tfacets no_gc, fuel");
        println!(
            "\tlet s={}\n\tlet want={}",
            literal(s),
            literal(&sha256_bytes(s))
        );
        println!("\tvar dst: FixedArray[u8, 32]=fixed_new()");
        println!(
            "\tif loader_sha256_bytes(data: s, edit dst: dst.as_mut_slice())!=32: return false"
        );
        println!("\tfor j in 0..<32:\n\t\tif dst[j]!=want[j]: return false");
        println!("\treturn loader_sha256_prefix_8(s)=={prefix}\n");
    }
}

fn manifests(source: &str) {
    let mut urls = vec!["https://ok.example/api".to_owned()];
    let test = source.split("fn exls_url_admission").nth(1).unwrap();
    for line in test.lines() {
        if let Some((_, tail)) = line.split_once('"') {
            if let Some((url, _)) = tail.split_once('"') {
                if url.contains(':') {
                    urls.push(url.replace("\\\\", "\\"));
                }
            }
        }
    }
    let mut cases = Vec::new();
    for url in urls {
        let row = ExlsRow {
            method: "GET".into(),
            url,
            headers: vec![("X-A".into(), "π".into())],
            body: vec![0, 255],
        };
        let manifest = ExlsManifest {
            flags: 3,
            plan_sha256_prefix: sha256_prefix_8(b"abc"),
            pre_url_rows: vec![row.clone()],
        };
        let mut wire = encode(&manifest).unwrap_or_else(|_| {
            let mut raw = b"EXLS\x01\0\x03\0".to_vec();
            raw.extend(manifest.plan_sha256_prefix);
            raw.extend(b"\x01\x03\0GET");
            raw.extend(u16::try_from(row.url.len()).unwrap().to_le_bytes());
            raw.extend(row.url.as_bytes());
            raw.extend([0; 5]);
            raw
        });
        if cases.is_empty() {
            for i in 0..wire.len() {
                cases.push((wire[..i].to_vec(), false));
            }
            for i in 0..wire.len() {
                wire[i] ^= 255;
                cases.push((wire.clone(), false));
                wire[i] ^= 255;
            }
            let mut longer = wire.clone();
            longer.push(0);
            cases.push((longer, false));
        }
        cases.push((wire.clone(), false));
        cases.push((wire, true));
    }
    let codes = [
        "",
        "header",
        "size",
        "magic",
        "version",
        "flags",
        "plan-digest",
        "rows",
        "headers",
        "headers",
        "str",
        "str",
        "body",
        "body",
        "body",
        "method",
        "url",
        "headers",
        "header-name",
        "header-value",
        "header-forbidden",
        "str",
        "trailing",
    ];
    for (i, (s, clear)) in cases.iter().enumerate() {
        let expected = match decode(s, Some(b"abc"), *clear) {
            Ok(_) => 0,
            Err(e) if e.contains("truncated string") => 11,
            Err(e) if e.contains("invalid UTF-8") => 21,
            Err(e) if e.contains("headers: count") => 9,
            Err(e) if e.contains("body: truncated payload") => 14,
            Err(e) if e.contains("exls.body: ") && e.contains("exceeds") => 13,
            Err(e) => codes
                .iter()
                .position(|c| e.starts_with(&format!("exls.{c}:")))
                .unwrap(),
        };
        println!("pub fn test_loader_exls_{i}() -> bool:\n\tfacets no_gc, fuel");
        println!(
            "\treturn loader_round(s: {}, clear: {clear}, expected: {expected})\n",
            literal(s)
        );
    }
}

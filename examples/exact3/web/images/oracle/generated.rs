use exact_plan::Value;
use std::io::Write;
mod k {
    include!("webimages.rs");
}
mod plan {
    include!("imageplan.rs");
}

#[derive(Default)]
struct Reference {
    rows: Vec<[u32; 8]>,
    text: Vec<u8>,
}
impl Reference {
    fn push(&mut self, row: [u32; 8]) -> u32 {
        self.rows.push(row);
        self.rows.len() as u32 + 2
    }
    fn string(&mut self, s: &str) -> (u32, u32) {
        let start = self.text.len() as u32 + 7;
        self.text.extend(s.as_bytes());
        (start, s.len() as u32)
    }
    /* value methods */
}
fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn resource(data: &[u8], file: Option<&mut std::fs::File>) -> bool {
    let mut oracle = Reference::default();
    let valid = Value::from_bytes(data).is_ok();
    oracle.resource(42, data);
    let mut rows = vec![u32::MAX; data.len() * 8];
    let mut text = vec![0xff; data.len()];
    let got = plan::web_assets_resource(data, 42, 3, 7, &mut rows, &mut text).unwrap();
    let want = if valid {
        (oracle.rows.len() as i64) << 32 | oracle.text.len() as i64
    } else {
        -2
    };
    assert_eq!(got, want, "resource {data:?}");
    assert_eq!(
        &rows[..oracle.rows.len() * 8],
        oracle.rows.as_flattened(),
        "resource {data:?}"
    );
    assert_eq!(&text[..oracle.text.len()], oracle.text, "resource {data:?}");
    if let Some(f) = file {
        let bytes: Vec<_> = oracle
            .rows
            .as_flattened()
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect();
        writeln!(
            f,
            "{}\t{}\t{}\t{want}",
            hex(data),
            hex(&bytes),
            hex(&oracle.text)
        )
        .unwrap();
    }
    valid
}
fn main() {
    let mut file = std::fs::File::create(std::env::args_os().nth(1).unwrap()).unwrap();
    let mut seed = 0x5c11_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    let mut values = 0;
    let mut literals = 0;
    let mut paths = 0;
    let mut quoted = 0;
    let mut lookups = 0;
    let mut collections = 0;
    let parts = [
        "", "a", "..", "/", "?x#", "é", "<x>", "\\", "\n", "\0", "\u{2028}", "-->", ".txt", "//",
        "\"", "😀", "asset", "a.b.",
    ];
    let escapes = [
        r#"\n"#,
        r#"\u0000"#,
        r#"\u00df"#,
        r#"\uD834\uDD1E"#,
        r#"\ud800"#,
        r#"\udfff"#,
        r#"\b"#,
        r#"\f"#,
        r#"\q"#,
        r#"\/"#,
        "\t",
        " \r\n",
        "",
        r#"\""#,
        "€",
    ];
    for i in 0..1_000_000 {
        let mut s =
            ["assets/", "/assets/", "//assets/", "", "x/", "assets/./"][next() % 6].to_owned();
        for _ in 0..next() % 8 {
            s.push_str(parts[next() % parts.len()]);
        }
        let mut dst = vec![0; s.len() * 6 + 128];
        let mut scratch = dst.clone();
        let digest = &"0123456789abcdef"[..next() % 17];
        let expected = hashed_path(&s, digest);
        let n = k::web_assets_hashed_path(s.as_bytes(), digest.as_bytes(), &mut dst).unwrap();
        assert_eq!(n, expected.len() as i64, "path {s:?}");
        assert_eq!(&dst[..n as usize], expected.as_bytes(), "path {s:?}");
        let expected = url(&s);
        let n = k::web_assets_url(s.as_bytes(), &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], expected.as_bytes(), "url {s:?}");
        paths += 1;
        lookups += index_case(&s, parts[i % parts.len()]);
        collections += 1;
        let expected = escape_inline_script(&serde_json::to_string(&s).unwrap());
        let n = k::web_media_quote(s.as_bytes(), &mut scratch, &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], expected.as_bytes(), "quote {s:?}");
        quoted += 1;
        let mut json = if i % 3 == 0 {
            serde_json::to_vec(&s).unwrap()
        } else {
            let mut j = String::from(" \n\t\"");
            for _ in 0..next() % 7 {
                j.push_str(escapes[next() % escapes.len()]);
            }
            j.push_str("\" \r\n");
            j.into_bytes()
        };
        if i % 7 == 0 {
            let at = next() % json.len();
            json[at] = next() as u8;
        }
        if i % 11 == 0 {
            json.truncate(next() % (json.len() + 1));
        }
        let got = k::web_media_literal(42, &json, &mut dst).unwrap();
        match std::str::from_utf8(&json) {
            Err(_) => assert_eq!(got, -2, "UTF8 {json:?}"),
            Ok(t) => match serde_json::from_str::<String>(t) {
                Ok(v) => {
                    assert_eq!(got, v.len() as i64, "literal {json:?}");
                    assert_eq!(&dst[..got as usize], v.as_bytes(), "literal {json:?}");
                    literals += 1;
                }
                Err(_) => assert_eq!(got, -3, "dynamic {json:?}"),
            },
        }
        let mut data = match i % 10 {
            0 => (0..next() % 40).map(|_| next() as u8).collect(),
            1 => {
                let mut b = vec![0];
                b.extend(seed_bits(i, next()).to_le_bytes());
                b
            }
            2 => vec![1, next() as u8],
            3 => {
                let mut b = vec![5; [0, 1, 63, 64, 65][next() % 5]];
                b.push(3);
                b
            }
            4 => vec![6, 0, 0, 0, 0],
            5 => vec![7, 2, 0, 0, 0, 4, 5, 6, 2, 0, 0, 0, 3, 1, 1],
            _ => {
                let mut b = vec![7, 2, 0, 0, 0, 3, 6, 1, 0, 0, 0, 5, 2];
                b.extend((s.len() as u32).to_le_bytes());
                b.extend(s.as_bytes());
                b
            }
        };
        if i % 6 == 0 && !data.is_empty() {
            let j = next() % data.len();
            data[j] = next() as u8;
        }
        if i % 13 == 0 {
            data.truncate(next() % (data.len() + 1));
        }
        if i % 17 == 0 {
            data.push(0);
        }
        if i < 256 {
            data = vec![i as u8];
        }
        values += usize::from(resource(
            &data,
            if (256..316).contains(&i) {
                Some(&mut file)
            } else {
                None
            },
        ));
    }
    println!(
        "{}",
        serde_json::json!({"hashed_bytes":stream_cases(),"seed":0x5c11,"literal":{"accepted":literals,"refused":1_000_000-literals},
        "resource":{"accepted":values,"refused":1_000_000-values},"paths":{"accepted":paths,"refused":0},"quotes":quoted,"collections":collections,"cache_hits":lookups})
    );
}
fn seed_bits(i: usize, x: usize) -> u64 {
    if i % 11 == 0 {
        0x7ff0000000000000 | x as u64
    } else {
        (x as u64) << 32
    }
}

// Compare first-seen collection with Rust ordering on the same strings.
// Suffix collisions create duplicate keys with different source offsets.
fn index_case(input: &str, suffix: &str) -> usize {
    let second = format!("assets/{suffix}");
    let third = format!("/{second}?copy");
    let mentioned = [input, &second, "assets/b", &third, "assets/a", input];
    let mut pool = String::new();
    let mut ends = Vec::new();
    let mut encounter = Vec::new();
    let mut keys = std::collections::BTreeMap::new();
    for s in mentioned {
        pool.push_str(s);
        ends.push(pool.len() as u32);
        if s.starts_with("//") {
            continue;
        }
        let key = s.trim_start_matches('/').split(['?', '#']).next().unwrap();
        if key.starts_with("assets/") && !keys.contains_key(key) {
            encounter.push(key);
            keys.insert(key, encounter.len() as u32);
        }
    }
    let mut names = [0; 12];
    let count = k::web_assets_collect(pool.as_bytes(), &ends, &mut names).unwrap();
    assert_eq!(count, keys.len() as i64, "collect {mentioned:?}");
    let names = &names[..count as usize * 2];
    let mut table = [0; 18];
    let n = k::web_assets_index(pool.as_bytes(), names, &mut table).unwrap();
    assert_eq!(n, count, "index {mentioned:?}");
    let table = &table[..n as usize * 3];
    for (i, (key, slot)) in keys.iter().enumerate() {
        let start = table[i * 3] as usize;
        assert_eq!(
            &pool[start..start + table[i * 3 + 1] as usize],
            *key,
            "index {mentioned:?}"
        );
        assert_eq!(table[i * 3 + 2], *slot, "slot {mentioned:?}");
        assert_eq!(
            k::web_assets_lookup(pool.as_bytes(), table, key.as_bytes()).unwrap(),
            i as i64 + 1,
            "hit {mentioned:?}"
        );
    }
    assert_eq!(
        k::web_assets_lookup(pool.as_bytes(), table, b"absent").unwrap(),
        0,
        "miss {mentioned:?}"
    );
    keys.len()
}

// Compare both SHA padding branches and the u32 byte-count crossing.
// Reuse the same 1 MiB slab. The digest covers every byte in order.
fn stream_cases() -> u64 {
    use sha2::{Digest, Sha256};
    let mut dst = std::fs::File::create(std::env::args_os().nth(2).unwrap()).unwrap();
    let data: Vec<u8> = (0..1 << 20).map(|i| (i % 251) as u8).collect();
    for size in [
        0, 1, 55, 56, 63, 64, 65, 119, 120, 127, 128, 129, 191, 192, 193,
    ] {
        let bytes = &data[..size];
        for cut in (0..=size).step_by(64) {
            writeln!(dst, "{size}\t{cut}\t{:x}", Sha256::digest(bytes)).unwrap();
        }
    }
    let mut words = [0; 8];
    let mut digest = [0; 64];
    let mut hash = Sha256::new();
    let mut offset = 0u64;
    let end = (1u64 << 32) + 57;
    while offset < end {
        let bytes = &data[..(end - offset).min(data.len() as u64) as usize];
        let next = offset + bytes.len() as u64;
        hash.update(bytes);
        assert_eq!(
            plan::web_assets_chunk(bytes, offset, next == end, &mut words, &mut digest).unwrap(),
            0,
            "chunk at {offset}"
        );
        offset = next;
    }
    assert_eq!(
        std::str::from_utf8(&digest).unwrap(),
        format!("{:x}", hash.finalize())
    );
    offset
}

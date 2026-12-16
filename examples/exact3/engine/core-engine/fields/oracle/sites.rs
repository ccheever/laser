mod site_impl {
    include!(env!("CE_SITES"));
    pub fn digest(message: &[u8]) -> [u8; 32] {
        sha256(message)
    }
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

fn entry(kind: u8, id: u64, path: &[u8], range: [u32; 6]) -> Vec<u8> {
    let mut data = vec![kind];
    data.extend(id.to_le_bytes());
    data.extend((path.len() as u32).to_le_bytes());
    data.extend(path);
    for n in range {
        data.extend(n.to_le_bytes());
    }
    data
}

fn table(body: &[u8]) -> Vec<u8> {
    let mut data = b"XST\x01".to_vec();
    data.extend(site_impl::digest(b"abc"));
    data.extend(body);
    data.extend(site_impl::digest(&data));
    data
}

fn sites() {
    let good = [2, 7, 1, 2, 2, 1];
    let e = entry(0, 1, b"a/b", good);
    let empty = table(&[]);
    let mut inputs = vec![vec![], empty[..67].into(), empty.clone()];
    for at in [0, 3, 4, 35, 36, 67] {
        let mut data = empty.clone();
        data[at] ^= 1;
        inputs.push(data);
    }
    for n in [1, 8, 12, 13, 15, 39] {
        inputs.push(table(&e[..n]));
    }
    for n in [1, 32, 33, 34] {
        inputs.push(table(&vec![9; n]));
    }
    for p in [
        b"".as_slice(),
        b"/",
        b"/b",
        b"a//b",
        b"a/",
        b"a/../b",
        b"..",
        b"a\\b",
        b"\xff",
        b".",
        b"a/...",
    ] {
        inputs.push(table(&entry(0, 1, p, good)));
    }
    for (idx, val) in [
        (0, 8),
        (0, 7),
        (2, 0),
        (3, 0),
        (4, 0),
        (5, 0),
        (2, 3),
        (2, 2),
        (3, 1),
    ] {
        let mut r = good;
        r[idx] = val;
        inputs.push(table(&entry(0, 1, b"abc", r)));
    }
    for k in [0, 1, 8, 10, 255] {
        inputs.push(table(&[e.clone(), entry(k, 1, b"b", good)].concat()));
    }
    // Equal lengths, different bytes and then a repeated first name.
    inputs.push(table(
        &[
            e.clone(),
            entry(0, 2, b"a/c", good),
            entry(0, 0, b"a/b", good),
        ]
        .concat(),
    ));
    for p in [b"xx".as_slice(), b"a/..", b"../a", b".../x", b"a/./b"] {
        inputs.push(table(&entry(0, 1, p, good)));
    }
    for n in [0, 1, 2, 3, 4, u32::MAX] {
        let mut bytes = e.clone();
        bytes[9..13].copy_from_slice(&n.to_le_bytes());
        inputs.push(table(&bytes));
    }
    let mut entries = e.clone();
    entries.extend(entry(0, 2, ".例".as_bytes(), [0, u32::MAX, 1, 1, 1, 1]));
    entries.extend(entry(0, 0, b"a/b", [3, 4, 1, 1, 1, 1]));
    entries.extend(entry(0, 1 + (1 << 32), b"c", good));
    entries.extend(entry(0, u32::MAX as u64, b"a", good));
    entries.extend([9; 33]);
    inputs.push(table(&entries));
    let mut seed = 43u64;
    for _ in 0..10 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut b = e.clone();
        b[(seed % 40) as usize] ^= (seed >> 56) as u8;
        inputs.push(table(&b));
    }
    for data in inputs {
        print!("site\t{}\t", hex(&data));
        match site_impl::DevelopmentSites::read(&data, b"abc") {
            Ok(mut map) => {
                print!("ok");
                assert!(map.sources().is_empty());
                for decl in [2, 1, 0, u32::MAX, 3, 2] {
                    print!("\t{decl}");
                    if let Some(site) = map.node_site(decl) {
                        assert_eq!(site.declaration, Some(decl));
                        assert!(
                            site.tokens.is_empty()
                                && site.contract_revision.is_none()
                                && site.instance.is_none()
                        );
                        let s = site.source;
                        print!(",{},{},{}", s.file, s.start, s.end);
                    }
                }
                println!(
                    "\t{}",
                    map.sources()
                        .iter()
                        .map(|s| hex(s.as_bytes()))
                        .collect::<Vec<_>>()
                        .join(",")
                );
            }
            Err(msg) => println!("{msg}"),
        }
    }
    let test = include_str!(concat!(
        env!("RUST_TREE"),
        "/engine/core-engine/src/sites.rs"
    ));
    let msg = test
        .split_once("let digest = sha256(b\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap()
        .as_bytes();
    println!("sha\t{}\t{}", hex(msg), hex(&site_impl::digest(msg)));
    for len in [55, 56, 57, 119, 120, 121] {
        let bytes = vec![21; len];
        println!("sha\t{}\t{}", hex(&bytes), hex(&site_impl::digest(&bytes)));
    }
}

use super::*;
fn check(bytes: &[u8], bound: u64, emit: bool) -> bool {
    let mut raw = Vec::new();
    let stock = MultiGzDecoder::new(bytes).take(bound).read_to_end(&mut raw);
    let want = match stock {
        Err(e) => Err(e.to_string()),
        Ok(_) if raw.len() as u64 >= bound => {
            Err("expected a complete bounded tar archive".to_string())
        }
        Ok(_) => Ok(raw),
    };
    let got = xtc_unpack::gunzip(bytes, bound).map_err(|e| {
        assert_eq!(e.code, "toolchain.archive-truncated");
        assert!(e.remedy.is_none());
        e.reason
    });
    assert_eq!(
        got,
        want,
        "gzip {} bytes, bound {bound}, prefix {:?}",
        bytes.len(),
        &bytes[..bytes.len().min(18)]
    );
    if emit {
        let (err, value) = match &want {
            Ok(v) => ("", v.as_slice()),
            Err(e) => (e.as_str(), &[][..]),
        };
        println!("{}", json!(["gunzip", bytes, bound, err, value]));
    }
    want.is_ok()
}

fn pack(input: &[u8], level: Compression) -> Vec<u8> {
    let mut g = GzBuilder::new().write(Vec::new(), level);
    g.write_all(input).unwrap();
    g.finish().unwrap()
}
fn with_fields() -> Vec<u8> {
    let mut src = GzBuilder::new()
        .extra(vec![1, 2, 3])
        .filename("tool")
        .comment("origin")
        .write(Vec::new(), Compression::fast());
    src.write_all(b"abc").unwrap();
    let mut data = src.finish().unwrap();
    data[3] |= 2;
    let mut crc = flate2::Crc::new();
    crc.update(&data[..27]);
    data.splice(27..27, (crc.sum() as u16).to_le_bytes());
    data
}
pub fn fixed() {
    let fields = with_fields();
    assert!(check(&fields, 64, true));
    for i in 0..fields.len() {
        check(&fields[..i], 64, true);
    }
    for i in [
        0,
        1,
        2,
        3,
        11,
        26,
        27,
        28,
        fields.len() - 1,
        fields.len() - 8,
    ] {
        let mut bad = fields.clone();
        bad[i] ^= if i == 3 { 128 } else { 1 };
        check(&bad, 64, true);
    }
    let mut concat = Vec::new();
    for text in [&b""[..], b"one", b"two", b"three"] {
        concat.extend(gzip(text).unwrap());
        for limit in [1, 3, 4, 6, 7, 11, 12, 32] {
            check(&concat, limit, true);
        }
    }
    let mut dynamic = Vec::new();
    for i in 0..1024 {
        dynamic.push(if i % 5 == 1 { b'A' } else { (i % 29) as u8 });
    }
    for b in [vec![], vec![0], b"abc".to_vec(), vec![b'k'; 259], dynamic] {
        for level in [
            Compression::none(),
            Compression::fast(),
            Compression::best(),
        ] {
            let g = pack(&b, level);
            let n = b.len() as u64;
            for cap in [1, n.max(1), n + 1, n + 2] {
                check(&g, cap, true);
            }
            for trim in [1, 4, 8, 9] {
                check(&g[..g.len() - trim], 2048, true);
            }
        }
    }
    for body in [vec![7], vec![1, 0, 0, 0, 0], vec![0x03, 2, 0]] {
        let mut bytes = vec![31, 139, 8, 0, 0, 0, 0, 0, 0, 0];
        bytes.extend(body);
        bytes.extend([0; 8]);
        check(&bytes, 64, true);
    }
    // With exactly ten invalid bytes the fixed header is complete.
    assert!(!check(&[0; 10], 64, true));
    let mut long = gzip(b"abc").unwrap();
    long[3] |= 8;
    long.splice(10..10, std::iter::repeat_n(97, 65535).chain([0]));
    assert!(check(&long, 10, false));
    long.insert(10, 97);
    assert!(!check(&long, 10, false));
}
pub fn generated() {
    let seed = 0x677a69706d656d21u64;
    let mut state = seed;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut bank = Vec::new();
    for i in 0..256 {
        let data = (0..i).map(|_| (next() % 43) as u8).collect::<Vec<_>>();
        let mut packed = pack(&data, Compression::new((i % 10) as u32));
        if i % 5 == 0 {
            packed.extend(pack(&data, Compression::fast()));
        }
        if i % 7 == 0 {
            let n = packed.len();
            packed[n - 8] ^= 1;
        }
        bank.push(packed);
    }
    let mut ok = 0;
    for _ in 0..1_000_000 {
        let src = &bank[(next() % 256) as usize];
        let n = if next() % 4 == 0 {
            src.len() - (next() as usize % 9)
        } else {
            src.len()
        };
        if check(&src[..n], next() % 512 + 1, false) {
            ok += 1;
        }
    }
    println!(
        "{}",
        json!({"kind":"gunzip","ok":ok,"refused":1_000_000-ok,"seed":seed})
    );
}

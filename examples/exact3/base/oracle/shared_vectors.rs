fn radix() {
    for (i, x) in [0, 9, 10, 15, 16, 255, 0xabcdef, seed(42), u64::MAX]
        .into_iter()
        .enumerate()
    {
        start(i);
        println!("\tvar buf: FixedArray[u8, 24]=fixed_new()");
        let c = [b'0', b'9', b'A', b'F', b'a', b'f', b'/', b'G', 255][i];
        let n = (c as char).to_digit(16).unwrap_or(16);
        println!("\tif base_nibble({c})!={n}: return false");
        let q = [
            "0000", "aF90", "FFFF", "abc", "x111", "001g", "000+", "D800", "fff0",
        ][i];
        let expected = if q.len() == 4 {
            u32::from_str_radix(q, 16).unwrap_or(65536)
        } else {
            65536
        };
        println!("\tif base_hex4(s: b\"_{q}\", at: 1)!={expected}: return false");
        for upper in [false, true] {
            let c = char::from_digit(n, 16).unwrap_or('\0');
            let c = if upper { c.to_ascii_uppercase() } else { c } as u8;
            println!("\tif base_hex_digit(n: {n}, upper: {upper})!={c}: return false");
            let s = if upper {
                format!("_{x:016X}")
            } else {
                format!("_{x:03}")
            };
            println!(
                "\tbuf[0]=95\n\tif base_padded(x: {x}, hex: {upper}, upper: {upper}, width: {}, at: 1, edit dst: buf.as_mut_slice())!={}: return false",
                if upper { 16 } else { 3 },
                s.len()
            );
            bytes("buf", s.as_bytes());
        }
        end();
    }
}

fn scalars() {
    for (i, x) in [
        0, 10, 32, 127, 128, 0x85, 0x7ff, 0x800, 0x200a, 0xd7ff, 0xd800, 0xdfff, 0xe000, 0xffff,
        0x10000, 0x10ffff, 0x110000, 65, 97, 49, 0xdf, 0xfb03, 0x0130, 0x1c89, 0x2163, 0x3a3, 0x200b, 0x1e9e, 0xAB70, 0x10d50, 0x16ea0,
    ]
    .into_iter()
    .enumerate()
    {
        start(100 + i);
        let mut want = [0; 5];
        let ch = char::from_u32(x);
        let stop = ch.map_or(-2, |c| 1 + c.encode_utf8(&mut want[1..]).len() as i64);
        println!(
            "\tvar buf: FixedArray[u8, 5]=fixed_new()\n\tif base_encode_scalar(x: {x}, at: 1, edit dst: buf.as_mut_slice())!={stop}: return false"
        );
        bytes("buf", &want);
        println!(
            "\tif base_whitespace({x})!={}: return false",
            ch.is_some_and(char::is_whitespace)
        );
        for (name,pred) in [
            ("alphabetic",char::is_alphabetic as fn(char)->bool), ("numeric",char::is_numeric),
            ("alphanumeric",char::is_alphanumeric), ("control",char::is_control),
            ("lowercase",char::is_lowercase), ("uppercase",char::is_uppercase)] {
            println!("\tif base_{name}({x})!={}: return false",ch.is_some_and(pred));
        }
        println!("\tvar mapped: FixedArray[u32, 3]=fixed_new()");
        for upper in [false,true] {
            let s=ch.map(|c| if upper {c.to_uppercase().collect::<String>()} else {c.to_lowercase().collect()});
            let n=s.as_ref().map_or(-2,|s|s.chars().count() as i64);
            if n>0 {
                println!("\tif base_char_case(x: {x}, upper: {upper}, edit dst: mapped.as_mut_slice().take_mut({}))!=-1: return false",n-1);
            }
            println!("\tif base_char_case(x: {x}, upper: {upper}, edit dst: mapped.as_mut_slice())!={n}: return false");
            for (j,c) in s.unwrap_or_default().chars().enumerate() {
                println!("\tif mapped[{j}]!={}: return false",c as u32);
            }
        }
        end();
    }
}

fn tokens() {
    for (i, s) in [
        b"\"\"" as &[u8],
        br#""a\u0000\n\"\/""#,
        br#""\ud83d\ude00""#,
        br#""\u+123""#,
        br#""\ud800\udfff""#,
        br#""\udbff\udfff""#,
        br#""\ud800\ue000""#,
        br#""\ud800""#,
        b"\"\xed\xa0\x80\"",
        b"\"\x01\"",
        b"\"unfinished",
        b"null",
        b"\"\xe2\x82\xac\"",
    ]
    .into_iter()
    .enumerate()
    {
        start(100 + i);
        let v = serde_json::from_slice::<String>(s);
        let mut input = vec![58];
        input.extend(s);
        input.extend(b",\xff");
        println!(
            "\tvar buf: FixedArray[u8, 16]=fixed_new()\n\tvar pos: FixedArray[u32, 1]=fixed_new()"
        );
        println!(
            "\tif base_unquote(s: {}, start: 1, edit next: pos.as_mut_slice(), edit dst: buf.as_mut_slice())!={}: return false",
            lit(&input),
            v.as_ref().map_or(-2, |x| x.len() as i64)
        );
        println!(
            "\tif pos[0]!={}: return false",
            if v.is_ok() { s.len() + 1 } else { 0 }
        );
        if let Ok(x) = v {
            bytes("buf", x.as_bytes());
        }
        end();
    }
}

fn cursor() {
    for n in 0..=9 {
        start(n);
        let x = seed(8792 + n as u64).wrapping_mul(0xff235537);
        let ok = (1..=8).contains(&n);
        let mut out = [0u8; 9];
        out[0] = 42;
        let mut le = [0u8; 8];
        if ok {
            le[..n].copy_from_slice(&x.to_le_bytes()[..n]);
            out[1..].copy_from_slice(&le);
        }
        println!(
            "\tvar dst: FixedArray[u8, 9]=fixed_new()\n\tvar p: FixedArray[u32, 2]=fixed_new()"
        );
        println!(
            "\tif not base_append(s: b\"*\", edit dst: dst.as_mut_slice(), edit state: p.as_mut_slice()): return false"
        );
        println!(
            "\tif base_write_le(edit dst: dst.as_mut_slice(), edit state: p.as_mut_slice(), x: {x}, n: {n})!={ok}: return false"
        );
        let pos = if ok { n + 1 } else { 1 };
        let err = if ok { 0 } else { 2 };
        println!("\tif p[0]!={pos} or p[1]!={err}: return false");
        bytes("dst", &out);
        println!(
            "\tp[0]=0\n\tp[1]=0\n\tif base_reserve(edit state: p.as_mut_slice(), limit: 9, n: 1)!=0: return false"
        );
        println!(
            "\tif base_read_le(s: {}, edit state: p.as_mut_slice(), n: {n})!={}: return false",
            lit(&out),
            u64::from_le_bytes(le)
        );
        println!("\tif p[0]!={pos} or p[1]!={err}: return false");
        end();
    }
}

fn checksum() {
    use std::hash::Hasher;
    let all: Vec<_> = (0..=255).collect();
    for (i, s) in [b"" as &[u8], b"123456789", b"foobar", b"\x00\xff", &all]
        .into_iter()
        .enumerate()
    {
        start(i);
        for (cast, answer) in [(false, crc32fast::hash(s)), (true, crc32c::crc32c(s))] {
            println!(
                "\tif base_crc32(prior: 0, s: {}, castagnoli: {cast})!={answer}: return false",
                lit(s)
            );
        }
        let mut h = fnv::FnvHasher::default();
        let prior = h.finish();
        h.write(s);
        println!(
            "\tif base_fnv64(prior: {prior}, s: {})!={}: return false",
            lit(s),
            h.finish()
        );
        end();
    }
}

fn bits() {
    start(100);
    let mut set = std::collections::BTreeSet::new();
    println!("\tvar buf: FixedArray[u64, 2]=fixed_new()");
    for id in [0, 63, 64, 127, 128, u32::MAX] {
        for op in [1, 1, 0, 3, 2, 0] {
            let want = if id >= 128 || op > 2 {
                2
            } else {
                let old = set.contains(&id) as u32;
                if op == 1 {
                    set.insert(id);
                }
                if op == 2 {
                    set.remove(&id);
                }
                old
            };
            println!(
                "\tif base_bit(edit words: buf.as_mut_slice(), id: {id}, op: {op})!={want}: return false"
            );
        }
    }
    end();
}

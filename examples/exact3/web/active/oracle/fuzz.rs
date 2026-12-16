#[path = "live_reader.rs"]
mod reader;
mod k {
    include!("webactive.rs");
}
fn main() {
    let tokens: &[&[u8]] = &[
        b"abc",
        b"\r",
        b"\n",
        b"**",
        b"~~",
        b"_",
        "🌱".as_bytes(),
        b" ",
        b"[",
        b"(b)",
        b"]",
        b"> ",
        b"# ",
        b"---",
        b"\t",
        b"\0",
        b"[x](foo)",
        b"'",
        b"!",
        b"\n1. ",
        b"\n- ",
        b"[]",
        b"()",
        b"\n\x60\x60\x60",
        b"\\",
        b"\xff",
        b"\x7f",
        b"\x60",
        b"\n\n",
        b"<",
        b"<>",
        b"\n# ",
    ];
    let mut w = vec![0; 4194304];
    let mut input = vec![0; 16384];
    let mut old = 0;
    let mut dst = vec![0; 131072];
    let mut seed = 1016u32;
    let mut bytes = vec![];
    let mut ok = 0;
    for i in 0..1_000_000 {
        bytes.clear();
        if i < 256 {
            bytes.push(i as u8)
        } else if i % 100000 == 0 {
            bytes.resize(16384, b'x')
        } else {
            for _ in 0..(i % 24) {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                bytes.extend(tokens[(seed >> 27) as usize]);
            }
        }
        if (256..384).contains(&i) {
            let extra: &[&[u8]] = &[
                b"\xed\xa0\x80",
                b"\xf4\x90\x80\x80",
                b"\xe2\x80",
                b"\xc3",
                b"> > ",
                b"\r\n",
                b"# ",
                b"\n",
                b"~~~",
                b"___[^1]: n\n",
                b"\n- ",
                b"\n\n",
            ];
            let token = extra[i % extra.len()];
            bytes = token.repeat(16384 / token.len());
            bytes.resize(16384, b' ');
        }
        let size = bytes.len() as u32;
        let prepared = k::web_active_reader_prepare(old, size, &mut input).unwrap();
        let p = reader::prepare(bytes.len());
        assert_eq!(prepared, i64::from(size), "case {i}, input {bytes:?}");
        assert_eq!(
            &input[..size as usize],
            unsafe { std::slice::from_raw_parts(p, size as usize) },
            "case {i}, input {bytes:?}"
        );
        old = size;
        input[..size as usize].copy_from_slice(&bytes);
        assert!(!p.is_null());
        unsafe {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
        }
        let r = reader::parse();
        let n = k::web_active_reader_parse(&bytes, &mut w, &mut dst).unwrap();
        let expected =
            (!r.is_null()).then(|| unsafe { std::slice::from_raw_parts(r, reader::size()) });
        let actual = (n >= 0).then(|| &dst[..n as usize]);
        assert_eq!(expected, actual, "case {i}, input {bytes:?}");
        assert_eq!(
            reader::size(),
            k::web_active_reader_size(n).unwrap() as usize
        );
        ok += actual.is_some() as usize;
    }
    println!("{ok} {}", 1_000_000 - ok);
}

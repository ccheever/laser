use serde_json::{Value, from_slice, to_vec};

fn check(s: &[u8]) {
    let want = from_slice::<Value>(s);
    let label = String::from_utf8_lossy(s);
    let mut tape = vec![u32::MAX; s.len()];
    let mut dst = vec![0xaa; want.as_ref().map_or(0, |v| to_vec(v).unwrap().len()) + 1];
    assert_eq!(base_accept(s).unwrap(), want.is_ok(), "accept {label:?}");
    let n = base_json(s, &mut tape, &mut dst).unwrap();
    if let Ok(v) = want {
        let bytes = to_vec(&v).unwrap();
        assert_eq!(n, bytes.len() as i64, "{label:?} -> {v}");
        assert_eq!(&dst[..bytes.len()], bytes, "{label:?} -> {v}");
        assert_eq!(dst[bytes.len()], 0xaa);
        assert_eq!(
            base_json(s, &mut tape, &mut dst[..bytes.len() - 1]).unwrap(),
            -1
        );
        assert_eq!(
            base_json(s, &mut tape[..s.len() - 1], &mut dst).unwrap(),
            -1
        );
    } else {
        assert_eq!(n, -2, "{label:?}");
        assert_eq!(dst, [0xaa]);
    }
    if let Ok(st) = std::str::from_utf8(s) {
        let bytes = to_vec(st).unwrap();
        let mut buf = vec![0; bytes.len()];
        assert_eq!(base_quote(s, &mut buf).unwrap(), bytes.len() as i64);
        assert_eq!(buf, bytes);
    } else {
        assert_eq!(base_quote(s, &mut dst).unwrap(), -2);
    }
}
include!("pull_cases.rs");

fn writer_cases() {
    let mut count = 0;
    documents(|s| {
        let v = from_slice::<Value>(s);
        let mut tape = vec![0u32; s.len()];
        assert_eq!(base_accept(s).unwrap(), v.is_ok());
        for pretty in [false, true] {
            let expected = v.as_ref().ok().map(|v| {
                if pretty {
                    serde_json::to_vec_pretty(v).unwrap()
                } else {
                    to_vec(v).unwrap()
                }
            });
            let mut dst = vec![0x55; expected.as_ref().map_or(0, Vec::len) + 1];
            let write = if pretty { base_json_pretty } else { base_json };
            let got = write(s, &mut tape, &mut dst).unwrap();
            if let Some(bytes) = expected {
                assert_eq!(got, bytes.len() as i64, "{s:?}");
                assert_eq!(&dst[..bytes.len()], bytes, "{s:?}");
                assert_eq!(dst[bytes.len()], 0x55);
                assert_eq!(
                    write(s, &mut tape, &mut dst[..bytes.len() - 1]).unwrap(),
                    -1
                );
            } else {
                assert_eq!(got, -2);
                assert_eq!(dst, [0x55]);
            }
        }
        count += 1;
    });
    println!("{count} compact and pretty pairs, exact byte and capacity checks");
}
fn main() {
    object_scale();
    writer_cases();
    token_cases();
    let examples: &[&[u8]] = &[
        br#" {"z":null,"a":[true,false,1.3,{"a":0,"a":1}],"\u0061":-0}"#,
        br#"["\u0000","\ud801\udc00","\/","\"","\b\f\n\r\t","\\"]"#,
        br#"{"":1,"a":3,"A":4,"\u0000":0,"\"":2,"a":[]}"#,
        br#"{"x":{"b":[{}],"a":1},"y":[[],{},1e-6]}"#,
        br#""\uD800x""#,
        br#""\udfff""#,
        br#""\uD800\uA000""#,
        b"",
        b"[",
        b"{,}",
        b"1.",
        b"[,] ",
        b"01",
        b"0e",
        b"nullx",
        b"\xef\xbb\xbf1",
        b"1e309",
        b"0e9999999999",
        b"1e-9999999999",
        b"1e999999999999",
        b"1.7976931348623157e308",
        b"-9223372036854775809",
        b"18446744073709551616",
        b"18446744073709551615",
        b"5e-324",
        "{\"ß\":\"✨\",\"α\":1}".as_bytes(),
    ];
    let mut count = 0;
    for &s in examples {
        check(s);
        count += 1;
        for i in 0..s.len() {
            check(&s[..i]);
            count += 1;
            for b in [0, 9, 32, 34, 44, 48, 58, 92, 93, 125, 255] {
                let mut m = s.to_vec();
                m[i] = b;
                check(&m);
                count += 1;
            }
        }
    }
    for n in [126, 127, 128, 129] {
        check(format!("{}0{}", "[".repeat(n), "]".repeat(n)).as_bytes());
        count += 1;
    }
    let mut g = Seed(12982735);
    for i in 0..10000 {
        let a = g.next();
        let s = format!(
            "{}{}.{}e{}",
            if i % 2 == 0 { "-" } else { "" },
            a,
            g.next(),
            (g.next() % 800) as i32 - 410
        );
        check(s.as_bytes());
        let obj = serde_json::json!({"name":format!("\0{}\n",char::from_u32((g.next()%0x110000) as u32).unwrap_or('?')),"items":[a,i,true,null,s],"x":{}});
        let mut v = to_vec(&obj).unwrap();
        check(&v);
        let j = g.next() as usize % v.len();
        v[j] = g.next() as u8;
        check(&v);
        check(&g.bytes(i % 31));
        count += 4;
    }
    println!("{count} JSON inputs");
    let s = examples[0];
    let mut tape = [0; 128];
    let mut dst = [0; 128];
    let mut r = [0; 128];
    bench(
        "json_object",
        2000,
        || {
            let n = base_json(bb(s), &mut tape, &mut dst).unwrap();
            bb(&dst);
            n
        },
        || {
            let v = from_slice::<Value>(bb(s)).unwrap();
            let mut slice = &mut r[..];
            serde_json::to_writer(&mut slice, &v).unwrap();
            let n = 128 - slice.len();
            bb(&r);
            n as i64
        },
    );
}

fn token_cases() {
    let mut g = Seed(85);
    let mut count=0;
    for i in 0..1_000_000 {
        let b = g.bytes(i % 61);
        let value = String::from_utf8_lossy(&b);
        let mut input = vec![58];
        input.extend(to_vec(&value).unwrap());
        let stop = input.len();
        let mut encoded=vec![0;stop-1];
        assert_eq!(base_quote(value.as_bytes(),&mut encoded).unwrap(),encoded.len() as i64,"{input:?}");
        assert_eq!(encoded,input[1..],"{input:?}");
        count+=1;
        input.push(44);
        let mut pos = [0];
        let mut dst = vec![0; value.len()];
        assert_eq!(
            base_unquote(&input, 1, &mut pos, &mut dst).unwrap(),
            value.len() as i64
        );
        assert_eq!(pos, [stop as u32]);
        assert_eq!(dst, value.as_bytes());
        if !dst.is_empty() {
            dst.pop();
            pos[0] = 98;
            assert_eq!(base_unquote(&input, 1, &mut pos, &mut dst).unwrap(), -1);
            assert_eq!(pos, [98]);
        }
        let j = 1 + g.next() as usize % (stop - 1);
        input[j] ^= 1;
        let mut stream = serde_json::Deserializer::from_slice(&input[1..]).into_iter::<String>();
        let want = stream.next().unwrap();
        pos[0] = 0;
        dst.resize(input.len(), 0);
        let n = base_unquote(&input, 1, &mut pos, &mut dst).unwrap();
        match want {
            Ok(s) => {
                assert_eq!(n, s.len() as i64);
                assert_eq!(pos, [1 + stream.byte_offset() as u32]);
                assert_eq!(&dst[..s.len()], s.as_bytes());
            }
            Err(_) => {
                assert_eq!(n, -2);
                assert_eq!(pos, [0]);
            }
        }
    }
    println!("{count} quoted strings, tokens and single-bit changes");
}
include!("json_scale.rs");

use toml::Value;

fn fixtures() -> Vec<(String, Vec<u8>)> {
    // toml-test-data 2.14.1, valid() + invalid(), sorted by path.
    include_str!("fixtures.tsv")
        .lines()
        .map(|line| {
            let (name, hex) = line.split_once('\t').unwrap();
            let bytes = if hex == "-" {
                Vec::new()
            } else {
                (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                    .collect()
            };
            (name.to_owned(), bytes)
        })
        .collect()
}

fn boundaries() -> Vec<(String, Vec<u8>)> {
    let mut cases = Vec::new();
    // An extension outranks delayed conversion but must retain the numeric type.
    for doc in [
        "a=1e999\na.b=1",
        "a=1e999\n[a.b]",
        "a=-1e999\n[[a.b]]",
        "x={a=1e999,a.b=1}",
        "a=1.7976931348623159e308\na.b=1",
        "a=1.0\na.b=1", "a=1e308\na.b=1",
        "a=0x\na.b=1", "a=0x\n[a.b]",
        "a=9223372036854775808\n[[a.b]]",
        "a=1e999\na=2", "a=1e400\n[a]",
        "[[t.a]]\n[t]\na.b=1",
    ] {
        cases.push(doc.to_string());
    }
    // Deferred conversion errors follow sorted map order, after syntax.
    for doc in [
        "b=0x\na=0x",
        "b=1e999\na=1e999",
        "b=9223372036854775808\na=9223372036854775808",
        "a=1e999\nB=1e999",
        "[b]\nx=1e999\n[a]\nx=1e999",
        "a=1e999\nb=1e999",
        "b=1e999\na=",
        "b=1e999\na=0x\na=0o",
        "[a]\n[b]\nx=0b\n[a.c]\nx=0o",
        "b=1e999\n\"\\u0061\"=0o",
        "a=[{z=0x,a=0b},{A=1e999}]",
        "z=0b\na=[[0o,1e999],0x]",
        "[[t]]\nz=0b\nx=0x\n[[t]]\nA=0o",
        "a=0x\n''=0b",
        "é=1e999",
        "a=0xffffffffffffffffffffffffffffffff",
        "a=340282366920938463463374607431768211456",
        "a=2.0\na.x=1",
        "a=2001-03-03\na.x=1",
        "a={x={},x.y=2}",
        "a='a'\nb=2\nc=3\nd=4\ne=5\nf=6\ng=7\nh=8\ni=9\nj=00",
        "a={]",
        "a=+a.e",
        "a=-A.1",
        "a=+9.1",
        "\u{feff}",
        "a=24:00:00",
        "a=23:59:59",
        "a=23:60:00",
        "a=23:59:61",
        "a=2000-01-01T00:00:00+24:00",
        "a=2000-01-01T00:00:00+23:59",
        "a=2000-01-01T00:00:00-23:60",
        "a=2002-02-29",
        "a=2004-02-29",
        "a=1\na.b.c=2",
        "[[t.a]]\n[t]\na.b=1",
        "a.b.c=2\na.b.d=3",
        "abc=1\nab=2",
        "a=\"\\\\\"",
        "a=\"\\\\\" # end",
        "a.b=1\na.c=2",
        "a=0b2",
        "a=0xg",
        "a=0o8",
        "a=\"\x7f\"",
        "a=\"~\"",
        "a=1 # \x7f",
        "a=1 # ~",
        "a=0000-01-01",
        "a=9999-12-31",
        "a=2000-13-01",
        "a=2000-00-01",
        "a=23:59:60",
        "a=00:00:00",
        "a=00:00:00.000000001",
        "a=00:00:00.",
        "a=2000-01-01T00:00:00-24:00",
        "a=2000-01-01T00:00:00-23:59",
        "a=2000-01-01T00:00:00+00:00",
        "a=2000-01-01T00:00:00+00:60",
        "a=1e999\nz=0o",
        "z=0o\nab=1e999\na=0b",
        "z=[{y=1,z=0o}]\na.b.c=[{z=1,y=0b}]",
        "a=0\nb=[0,1,{A=2,b=0b}]\nc=0o",
        "a=0b\nb=1\nb=2",
        "z=0x\nb=3\n[b]",
        "a=0x\nb=0x\nb=]",
        "a=0x\nb=0x\nc=\"\\z\"",
        "a=0x\nb=0x\nc=1_",
        "'é'=0o\n'z'=0x",
        "a=0x\nA=0o\nB=0b",
        "a=\"\"\"\r\nhi\"\"\"",
        "a=\"\\e\"",
        "a=\"\"\"abc\"\"\"\"\"",
        "a=0x10000000000000000",
        "[=abc\n",
        "[a=abc\n",
        "a.b=1\n[a]",
        "z=1\nb=2\nbb=3\na=4\nba=5",
        "'é'=1\nA=2\n\"\\u0061\"=3\n''=4\n'ë'=5",
    ] {
        cases.push(doc.to_string());
    }
    for (i, days) in [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        .into_iter()
        .enumerate()
    {
        for day in [0, 1, days, days + 1] {
            cases.push(format!("a=2000-{:02}-{day:02}", i + 1));
        }
    }
    for n in [79, 80, 81, 82] {
        cases.push(format!("a={}0{}", "[".repeat(n), "]".repeat(n)));
        cases.push(format!("{}x=1", "a.".repeat(n - 1)));
    }
    for x in [
        "0x",
        "0o",
        "0b",
        "0x+1",
        "1e999",
        "+nan",
        "-nan",
        "-inf",
        "1e-324",
        "0.0",
        "-0.0",
        "9223372036854775807",
        "9223372036854775808",
        "-9223372036854775808",
        "-9223372036854775809",
        "0x7fff_ffff_ffff_ffff",
        "0x8000000000000000",
        "0b1_0",
        "0o7_0",
        "2000-02-29",
        "1900-02-29",
        "00:00",
        "23:59:60.99999999999",
        "12:00:00Z",
        "2012-01-01t07:08-00:30",
        "2000-01-01 12:00Z",
    ] {
        cases.push(format!("a={x}"));
    }
    for x in [
        "[[tab.arr]]\n[tab]\narr.va.l1=1\n",
        "[a]\n[[a]]\nx=",
        "a=1\n[a.]",
        "a={x.   ",
        "a=0DEADBEEF",
        "a=0B.",
        "a=1_a",
        "a=--.14e- 2",
        "a=\"hi\\\"",
        "a=\"\"\"s\\\"\"\"",
        "a=[{x=,1}]",
        "a={k}=true",
        "[tbl.\n]",
        "a=1\n[=\"\"\"\nx\"\"\"",
        "a=\"\\U0010ffff\"",
        "a=\"\\uD800\"",
        "a=1__0",
        "a.b.c=1\n[a.b]",
        "a.b=1\n[a.c]",
        "[a.b]\n[a]\nb.c=2",
        "[[a]]\n[a.x]\n[[a]]\n[a.x]",
        "x=1\n\"\\u0078\"=2",
        "a={b=1,b=2}",
        "'x'=false\nx=1",
        "a={x=1}\na.b=2",
        "[[x]]\n[x]",
        "x=[]\n[[x]]",
        "a=0\na=bad",
        "a=1\na=2\nb=]",
        "a='é'\r\nb=\"\\xFF\"",
        "\u{feff}a=true",
        "x=1\ry=1",
        "a=1_2.3_4e-0_2",
    ] {
        cases.push(x.to_string());
    }
    // Quotes join a bare token during bad-header recovery, but can
    // open a multiline string following a separator.
    for doc in [
        "[=a\"\"\"\n]\n\"\"\"",
        "[=\"\"\"\n]\n\"\"\"",
        "x={a='s' b=1}", "x={a='s', b=1}",
        "x={a='s' {b=1}}", "x={a='s' [1]}",
    ] {
        cases.push(doc.to_string());
    }
    // Eight AVL levels can hold 255 keys. Zero padding makes insertion
    // order lexicographic. Keep the auditor's unpadded 300-key case too.
    for count in [255, 256] {
        cases.push((0..count).map(|i| format!("k{i:03}={i}\n")).collect());
    }
    cases.push((0..300).map(|i| format!("k{i}={i}\n")).collect());
    cases
        .into_iter()
        .enumerate()
        .map(|(n, s)| (format!("edge{n}"), s.into_bytes()))
        .collect()
}

fn fuzz(n: usize) -> Vec<(String, Vec<u8>)> {
    let templates = [
        "k=1",
        "[a.b]\nx=0xAf",
        "a=[1,2,3,]",
        "s=\"hi\\t\"",
        "a={k=true,b='x'}",
        "[[a]]\nx.y=1\n[[a]]\nx.y=2",
        "a=2000-02-29T12:34:56Z",
        "a=-3.14e-2",
        "a=0o755",
        "a=false",
        "a='''\ntext\n'''",
        "a=\"\"\"\nabc\\\n def\"\"\"",
        "a=42\n#hello\nb=99\n",
        "a=[{x=1},{x=2}]",
    ];
    let alphabet = b"abc09_-.+ eETZ:=#[]{}\\\"',\t\r\n\0\x7f\xff";
    let mut seed = 0x3ade91u32;
    let mut next = |len: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % len
    };
    (0..n)
        .map(|i| {
            let mut s = templates[next(templates.len())].as_bytes().to_vec();
            for _ in 0..=next(3) {
                let j = next(s.len() + 1);
                let b = alphabet[next(alphabet.len())];
                match next(3) {
                    0 if j < s.len() => {
                        s.remove(j);
                    }
                    1 if j < s.len() => s[j] = b,
                    _ => s.insert(j, b),
                }
            }
            (format!("fuzz{i}"), s)
        })
        .collect()
}

fn answer(s: &[u8]) -> Result<Value, i64> {
    let doc = std::str::from_utf8(s).map_err(|e| -1 - e.valid_up_to() as i64)?;
    toml::from_str(doc).map_err(|e| e.span().map_or(-4294967298, |r| -1 - r.start as i64))
}

// Exercise compound diagnostics in real documents and mutate across
// UTF-8, quote, table, whitespace and radix boundaries.
fn corpus_fuzz(n: usize) -> Vec<(String, Vec<u8>)> {
    let docs = fixtures();
    let mut seed = 0x8149_753cu32;
    let mut next = |len: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % len
    };
    let alphabet = b"+-012_9Txeu\"'.,=\\ \r\n\t#[]{}\x7f\x00";
    (0..n)
        .map(|i| {
            let (name, orig) = &docs[next(docs.len())];
            let mut s = orig.clone();
            let j = next(s.len() + 1);
            let b = alphabet[next(alphabet.len())];
            match next(4) {
                0 if j < s.len() => {
                    s.remove(j);
                }
                1 if j < s.len() => s[j] = b,
                2 => s.truncate(j),
                _ => s.insert(j, b),
            }
            (format!("corpus{i}-{name}"), s)
        })
        .collect()
}

// Expected scalar fields from Rust, independent of the K source ranges.
fn fields(v: &Value) -> (u32, u32, u64, &str) {
    let mut payload = 0u64;
    let mut string = "";
    let tag = match v {
        Value::Table(_) => 1,
        Value::Array(_) => 5,
        Value::Integer(i) => {
            payload = *i as u64;
            7
        }
        Value::Float(x) => {
            payload = if x.is_nan() {
                0x7ff8000000000000
            } else {
                x.to_bits()
            };
            8
        }
        Value::Boolean(b) => {
            payload = *b as u64;
            9
        }
        Value::String(s) => {
            string = s;
            14
        }
        Value::Datetime(x) => {
            let mut time = 0u32;
            let mut ns = 0;
            if let Some(t) = x.time {
                time = t.hour as u32
                    | (t.minute as u32) << 5
                    | t.second.map_or(0, |t| t as u32 + 1) << 11;
                ns = t.nanosecond.map_or(0, |n| n + 1);
            }
            if let Some(offset) = x.offset {
                time |= match offset {
                    toml::value::Offset::Z => 1 << 30,
                    toml::value::Offset::Custom { minutes } => {
                        (2 << 30) | (((minutes + 1440) as u32) << 18)
                    }
                };
            }
            payload = time as u64 | (ns as u64) << 32;
            match (x.date, x.time, x.offset) {
                (None, _, _) => 11,
                (_, None, _) => 10,
                (_, _, None) => 12,
                _ => 13,
            }
        }
    };
    let date = match v {
        Value::Datetime(x) => x.date.map_or(0, |d| {
            (d.year as u32) << 16 | (d.month as u32) << 8 | d.day as u32
        }),
        _ => string.len() as u32,
    };
    (tag, date, payload, string)
}

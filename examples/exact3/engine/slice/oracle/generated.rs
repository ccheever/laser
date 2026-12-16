mod k {
    include!(env!("LANE_ABI"));
}
use toml::Value;
fn bytes(_: &[u8]) -> String {
    unreachable!()
}
mod oracle {
    include!(concat!(env!("EXACT_ORACLE"), "/parse.rs"));
    pub fn reference(s: &[u8]) -> Option<Vec<u8>> {
        let v = toml::from_str::<Value>(std::str::from_utf8(s).ok()?).ok()?;
        let mut out = vec![];
        for step in v["step"].as_array()? {
            out.push(1);
            let mut items = step.as_table()?.iter().collect::<Vec<_>>();
            items.sort_by_key(|(k, _)| *k);
            for (k, x) in items {
                out.push(match k.as_str() {
                    "name" => 17,
                    "holds" => 20,
                    "events" => 24,
                    "shown" => 45,
                    "root_width" => 46,
                    _ => unreachable!(),
                });
                write(&mut out, x)
            }
        }
        Some(out)
    }
}
fn main() {
    let mut x = 0x1d22c319u32;
    let mut count = 0;
    let mut dst = vec![0; 32768];
    let mut events = vec![0; 32768];
    let mut text = vec![0; 32768];
    for i in 0..1_000_000u32 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let nl = if x & 512 == 0 { "\n" } else { "\r\n" };
        let outer = if x & 256 == 0 {
            "[[step]]"
        } else {
            "[[ 'step' ]]"
        };
        let mut doc = format!("{outer} # {i}{nl}");
        let v = match i % 19 {
            0 => format!("name = \"\\u{:04x}z\"", x & 0xffff),
            1 => format!("shown=0x{x:x}"),
            2 => format!("events=[{{text=['id',\"é{x}\"]}}, {nl} {{back=false}},]"),
            3 => format!("holds = {}{nl}name='ä{x}'", x & 4096 == 0),
            4 => format!("name=\"\"\"{nl}abc\\{nl}  xyz{x}{nl}\"\"\""),
            5 => format!("name='a{x}'{nl}name='duplicate'"),
            6 => format!("name='unterminated{x}"),
            7 => format!("events=[{{press='x{x}'}}"),
            8 => format!("name=\"\\U{:08x}\"", x % 0x130000),
            9 => format!("shown=0b{:b}", x),
            10 => format!("shown=+{}_000", x),
            11 => format!("root_width={}.{}e{}", x, x % 100, x % 40),
            12 => format!("name=\"\"{nl}{outer}{nl}name='{x}'"),
            13 => format!("events=[{{text=[\"{x}\",\"b\"]}},{{press=''}}]"),
            14 => format!("shown=0o{x:o}"),
            15 => format!(
                "events={}0{}",
                "[".repeat((x % 95 + 1) as usize),
                "]".repeat((x % 95 + 1) as usize)
            ),
            16 => format!("name=\"x{x}\""),
            17 => format!(
                "shown={}",
                [
                    i64::MIN.to_string(),
                    i64::MAX.to_string(),
                    u64::MAX.to_string(),
                    "00".into(),
                    "1__0".into()
                ][x as usize % 5]
            ),
            _ => format!("'name'='{}'", "s".repeat((x % 512) as usize)),
        };
        let mut s = doc.as_bytes().to_vec();
        s.extend(v.as_bytes());
        if i % 19 == 16 {
            s.insert(doc.len() + 7, (i / 19) as u8)
        }
        let rust = oracle::reference(&s);
        let n = k::slice_document(&s, &mut events, &mut text, &mut dst).unwrap();
        assert!(!matches!(n, -1 | -3), "scratch short {i} {s:?}");
        assert_eq!(
            (n >= 0).then(|| &dst[..n as usize]),
            rust.as_deref(),
            "{i} {s:?}"
        );
        count += 1
    }
    // Only an arithmetic NaN may vary in sign or payload.
    for literal in [
        "nan", "-nan", "+nan", "-0.0", "+0.0", "inf", "-inf", "1e400", "-1e400",
    ] {
        let s = format!("[[step]]\nroot_width={literal}\n");
        let expected = oracle::reference(s.as_bytes());
        let n = k::slice_document(s.as_bytes(), &mut events, &mut text, &mut dst).unwrap();
        // Explicit infinities parse, overflowing decimal literals do not.
        let Some(expected) = expected else {
            assert!(matches!(literal, "1e400" | "-1e400"));
            assert_eq!(n, -2, "{s}");
            count += 1;
            continue;
        };
        assert_eq!(n, 7);
        assert_eq!(&expected[..3], &dst[..3]);
        let val = |bytes: &[u8]| f32::from_le_bytes(bytes[3..7].try_into().unwrap());
        let (a, b) = (val(&expected), val(&dst));
        assert!(
            (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits(),
            "{s}"
        );
        count += 1;
    }
    for input in [
        "step=[]\nstep.name='x'",
        "[step]\nx=1\n[[step]]",
        "[[step]]\nname.x=1\nname='x'",
        "[[step]]\nname='x'\nname.x=1",
    ] {
        assert!(oracle::reference(input.as_bytes()).is_none());
        assert_eq!(
            k::slice_document(input.as_bytes(), &mut events, &mut text, &mut dst).unwrap(),
            -2
        );
        count += 1;
    }
    println!("slice_document {count}");
}

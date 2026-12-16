pub fn cases() {
    let original = include_str!(env!("AT_LEDGER"));
    for bad in 0..=42 {
        let mut input = original.to_owned();
        if bad > 0 {
            let group = (bad - 1) % 21;
            let section = ["hello", "hello_delivery", "reference"][group / 7];
            let kind = if bad <= 21 { "ceiling" } else { "measured" };
            let field = [
                "apk",
                "library",
                "dex",
                "resources",
                "plan",
                "signature",
                "zip_overhead",
            ][group % 7];
            let header = format!("[{section}.{kind}]");
            let at = input.find(&header).unwrap();
            let start = at + input[at..].find(&format!("{field} = ")).unwrap() + field.len() + 3;
            let end = start + input[start..].find('\n').unwrap();
            input.replace_range(start..end, if bad <= 21 { "4095" } else { "99999999" });
        }
        let (mut actual, mut limits) = ([0; 21], [0; 21]);
        let status = ffi::at_read_ledger(
            input.as_bytes(),
            &mut vec![0; input.len()],
            &mut actual,
            &mut limits,
        )
        .unwrap();
        let raw: Ledger = toml::from_str(&input).unwrap();
        let rows = [raw.hello, raw.hello_delivery, raw.reference];
        let mut m = [0; 21];
        let mut c = [0; 21];
        let mut steps = String::from(
            "var m: FixedArray[u64,21]=fixed_new()|var c: FixedArray[u64,21]=fixed_new()",
        );
        for (i, row) in rows.iter().enumerate() {
            for (j, ((_, v), (_, cap))) in row
                .measured
                .parts()
                .into_iter()
                .zip(row.ceiling.parts())
                .enumerate()
            {
                let ix = i * 7 + j;
                m[ix] = v;
                c[ix] = cap;
                steps += &format!("|m[{ix}]={v}|c[{ix}]={cap}");
            }
        }
        assert_eq!(actual, m, "case {bad} {status}");
        assert_eq!(limits, c, "case {bad} {status}");
        let code = match Ledger::read(&input) {
            Ok(_) => 0,
            Err(e) => {
                let row = (bad - 1) % 21 / 7;
                let key = rows[row]
                    .measured
                    .parts()
                    .iter()
                    .position(|(name, _)| {
                        e.contains(&format!(".{name} ceiling"))
                            || e.starts_with(&format!("{name} exceeds"))
                    })
                    .unwrap();
                (row << 16)
                    | if e.contains("multiple") {
                        (key + 1) << 8
                    } else {
                        1 << key
                    }
            }
        };
        assert_eq!(status as usize, code);
        if matches!(bad, 0 | 1 | 21 | 22 | 42) {
            let mut answer=format!("var m: FixedArray[u64,21]=fixed_new()|var c: FixedArray[u64,21]=fixed_new()|var text: FixedArray[u8,1800]=fixed_new()|if at_read_ledger(s:,edit text: text.as_mut_slice(),edit measured: m.as_mut_slice(),edit ceiling: c.as_mut_slice())!={code}: return false");
            for i in 0..21 {
                answer += &format!("|if m[{i}]!={} or c[{i}]!={}: return false", m[i], c[i]);
            }
            answer += "|return true";
            emit("toml", input.as_bytes(), answer);
        }
        assert_eq!(ffi::at_ledger(&m, &c).unwrap() as usize, code);
        emit(
            "ledger",
            &[bad as u8],
            format!(
                "{steps}|return at_ledger(measured: m.as_slice(),ceiling: c.as_slice())=={code}"
            ),
        )
    }
    for invalid in [
        "".to_owned(),
        original.replace("dex = 4096", "dex = -1"),
        original.replace("[hello.", "[unknown."),
        original.replace("dex = 4096", "dex = false"),
        original.replace("dex = 4096", "dex = 4096\nextra = 1"),
        original.replace("dex = 4096", "wrong = 4096"),
        original.replace("dex = 4096", "dex ="),
        // A 53rd node after every ledger key: the reader stops with a full
        // buffer after indexing all 52, so only the event count refuses it.
        format!("{original}extra = 1\n"),
    ] {
        assert!(Ledger::read(&invalid).is_err());
        emit("toml",invalid.as_bytes(),"var m: FixedArray[u64,21]=fixed_new()|var c: FixedArray[u64,21]=fixed_new()|var text: FixedArray[u8,1800]=fixed_new()|return at_read_ledger(s:,edit text: text.as_mut_slice(),edit measured: m.as_mut_slice(),edit ceiling: c.as_mut_slice())==0xfffffffe".into())
    }
    // Integers whose high or low word crosses 2^31, a key after every row,
    // and renamed tables that keep the event count.
    let set = |input: &str, section: &str, kind: &str, field: &str, value: &str| -> String {
        let header = format!("[{section}.{kind}]");
        let at = input.find(&header).unwrap();
        let start = at + input[at..].find(&format!("{field} = ")).unwrap() + field.len() + 3;
        let end = start + input[start..].find('\n').unwrap();
        let mut out = input.to_owned();
        out.replace_range(start..end, value);
        out
    };
    let mut docs = Vec::new();
    for (measured, ceiling) in [("4294967295", "9223372032559808512"), ("2147483648", "9223372032559808512"),
        ("9223372032559808512", "9223372032559808512"), ("9223372036854771712", "9223372036854771712"),
        ("2147483647", "2147483648"), ("4294967296", "8589934592")] {
        for section in ["hello", "reference"] {
            let doc = set(&set(original, section, "ceiling", "apk", ceiling), section, "measured", "apk", measured);
            docs.push(doc);
        }
    }
    docs.push(format!("{original}\n[extra]\nx = 1\n"));
    docs.push(format!("{original}\nextra = 1\n"));
    docs.push(format!("extra = 1\n{original}"));
    docs.push(original.replace("9223372036854775807", "9223372036854775808"));
    for (from, to) in [("[hello.measured]", "[hello.measuree]"), ("[hello.ceiling]", "[hello.ceilinh]"),
        ("[reference.ceiling]", "[reference.ceilinh]"), ("[hello.measured]", "[hellp.measured]"),
        ("[hello_delivery.measured]", "[hello_deliverz.measured]")] {
        assert!(original.contains(from));
        docs.push(original.replacen(from, to, 1));
    }
    // A missing row or row part whose fields sit at the root instead, with one
    // extra root key so the event count stays at 52 nodes.
    docs.push(format!("x = 1\n{}", original.replacen("[hello.measured]", "[measured]", 1).replacen("[hello.ceiling]", "[ceiling]", 1)));
    let head = original.find("[hello.measured]\n").unwrap();
    let body = head + "[hello.measured]\n".len();
    let stop = body + original[body..].find("\n\n").unwrap() + 2;
    docs.push(format!("{}x = 1\n{}{}", &original[body..stop - 1], &original[..head], &original[stop..]));
    // Complete tables followed by a late failure: the event count is right
    // but the reader stops before linking siblings.
    for tail in ["= 1\n", "[hello.measured]\n", "[hello]\n", "x = \"\\q\"\n", "x = 1\nx = 2\n", "x\n", "[[hello]]\n"] {
        docs.push(format!("{original}\n{tail}"));
    }
    // Negative values whose high word is exactly 0x80000000.
    for value in ["-9223372036854775808", "-9223372032559808513"] {
        docs.push(set(original, "hello", "measured", "apk", value));
    }
    let mut accepted = 0;
    for input in docs {
        let (mut actual, mut limits) = ([0; 21], [0; 21]);
        let status = ffi::at_read_ledger(input.as_bytes(), &mut vec![0; input.len()], &mut actual, &mut limits).unwrap();
        let mut answer = format!("var m: FixedArray[u64,21]=fixed_new()|var c: FixedArray[u64,21]=fixed_new()|var text: FixedArray[u8,1800]=fixed_new()|if at_read_ledger(s:,edit text: text.as_mut_slice(),edit measured: m.as_mut_slice(),edit ceiling: c.as_mut_slice())!=");
        match (toml::from_str::<Ledger>(&input), Ledger::read(&input)) {
            (Ok(raw), Ok(_)) => {
                accepted += 1;
                answer += "0: return false";
                let rows = [raw.hello, raw.hello_delivery, raw.reference];
                for (i, row) in rows.iter().enumerate() {
                    for (j, ((_, v), (_, cap))) in row.measured.parts().into_iter().zip(row.ceiling.parts()).enumerate() {
                        let ix = i * 7 + j;
                        assert_eq!((actual[ix], limits[ix]), (v, cap));
                        answer += &format!("|if m[{ix}]!={v} or c[{ix}]!={cap}: return false");
                    }
                }
                assert_eq!(status, 0);
            }
            (Err(_), _) => {
                assert_eq!(status, 0xfffffffe, "{input}");
                answer += "0xfffffffe: return false";
            }
            (Ok(_), Err(e)) => panic!("{e}"),
        }
        answer += "|return true";
        emit("toml", input.as_bytes(), answer);
    }
    assert!(accepted >= 8, "{accepted}");
    use super::{fixture::*, original_delivery::inputs};
    let dir = tempfile::tempdir().unwrap();
    let current = app_with(&signed_root(&key(), now() - DAY));
    let expired = app_with(&signed_root(&key(), now() - 200 * DAY));
    let invalid = tempfile::tempdir().unwrap();
    std::fs::write(invalid.path().join("delivery.json"), b"{}").unwrap();
    for (i, app) in [&dir, &current, &expired, &invalid].into_iter().enumerate() {
        for product in [Product::Hello, Product::Reference] {
            let hello = matches!(product, Product::Hello);
            let result = inputs(dir.path(), product, app.path());
            let terminal = match result {
                Ok(None) => 0,
                Ok(Some(_)) => 5,
                Err(e) if e.starts_with("invalid ") => 7,
                Err(e) => panic!("{e}"),
            };
            let mut req = ffi::at_delivery(hello, 0, true).unwrap();
            let mut steps = format!("var r=at_delivery(hello: {hello},request: 0,succeeded: true)");
            for ok in [i != 0, true, i == 1, true] {
                if req == 0 || req > 4 {
                    break;
                }
                steps+=&format!("|if r!={req}: return false|r=at_delivery(hello: {hello},request: r,succeeded: {ok})");
                req = ffi::at_delivery(hello, req, ok).unwrap();
            }
            assert_eq!(req, terminal);
            emit(
                "delivery",
                &[i as u8],
                format!("{steps}|return r=={terminal}"),
            );
        }
    }
}

pub fn generated() {
    let original = include_str!(env!("AT_LEDGER"));
    let mut seed = 731u64;
    let mut count = 0;
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let n = seed >> 32;
        let end = ["\r", "\n", "\r\n", "", "\0", "#"][n as usize % 6];
        let value = [
            "[]", "{}", "-1", "0x00", "4096", "1_0", "true", "'''x'''", "\"x\"", "0.0",
        ][i % 10];
        let input = if i % 128 == 0 {
            let start = original.find("apk = ").unwrap() + 6;
            let mut doc = original.to_owned();
            doc.replace_range(
                start..start + original[start..].find('\n').unwrap(),
                if i % 256 == 0 { value } else { "4096" },
            );
            doc
        } else {
            format!("[hello.measured]{end}apk = {value} # {n}")
        };
        let status = ffi::at_read_ledger(
            input.as_bytes(),
            &mut vec![0; input.len()],
            &mut [0; 21],
            &mut [0; 21],
        )
        .unwrap();
        assert_eq!(
            Ledger::read(&input).is_ok(),
            status == 0,
            "{input:?} {status}"
        );
        count += 1;
    }
    eprintln!("COUNT ledger {count}");
}

pub fn fixture_cases() {
    use super::fixture::*;
    use ring::signature::KeyPair;
    let signer = key();
    let mut pair = [0; 64];
    assert!(ffi::at_test_key(&mut pair).unwrap());
    assert_eq!(&pair[32..], signer.public_key().as_ref());
    assert_eq!(ffi::at_fixture_step(0, true).unwrap(), 1);
    for t in [0, 1700000000, u64::MAX - 90 * DAY] {
        let text = signed_root(&signer, t);
        let mut buf = [0; 1024];
        let n = ffi::at_signed_root(&pair, t, &mut buf).unwrap();
        assert_eq!(&buf[..n as usize], text.as_bytes());
        emit("signed",text.as_bytes(),format!("var pair: FixedArray[u8,64]=fixed_new()|var dst: FixedArray[u8,1024]=fixed_new()|if not at_test_key(edit pair: pair.as_mut_slice()): return false|return at_signed_root(pair: pair.as_slice(),issued: 0x{t:x},edit dst: dst.as_mut_slice())==as_i64(s.len) and dst.as_slice().eq_at(0,s)"));
    }
    for s in ["", "ok", "a\n\t\0\"\\💡", &signed_root(&signer, 123)] {
        let app = app_with(s);
        let text = std::fs::read(app.path().join("delivery.json")).unwrap();
        let mut buf = vec![0; text.len()];
        let n = ffi::at_bootstrap_json(s.as_bytes(), &mut buf).unwrap();
        assert_eq!(&buf[..n as usize], text);
        let literal = s
            .as_bytes()
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        emit("bootstrap", &text,format!("var dst: FixedArray[u8,{}]=fixed_new()|return at_bootstrap_json(root: b\"{literal}\",edit dst: dst.as_mut_slice())==as_i64(s.len) and dst.as_slice().eq_at(0,s)",text.len()));
    }
}

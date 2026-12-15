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
        assert_eq!(ffi::at_ledger(&m, &c).unwrap() as usize, code);
        emit(
            "ledger",
            &[bad as u8],
            format!(
                "{steps}|return at_ledger(measured: m.as_slice(),ceiling: c.as_slice())=={code}"
            ),
        )
    }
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

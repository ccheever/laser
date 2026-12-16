// Compare canonical output from the typed row boundary, including byte inputs.
fn generated() {
    let mut seed = 3751u32;
    let mut input = Vec::new();
    let mut buf = vec![0; 65536];
    let mut tape = vec![0; 4 * buf.len() + 4];
    let mut dst = vec![0; buf.len()];
    let mut bytes = vec![0; buf.len()];
    let mut stack = vec![0; buf.len()];
    let empty = ffi::StyleCell {
        tag: 0,
        count: 0,
        start: 0,
        size: 0,
        value: 0,
    };
    let mut rows = vec![empty; 8192];
    let mut total = 0u64;
    let mut accepted = 0u64;
    for root in 0..8 {
        for i in 0..1_000_000 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let x = seed as usize;
            let arg = [r#""a\n\"é""#, r#""""#, r#""\uD83D\uDE00""#, r#""x\\y""#][x % 4];
            let range = format!(
                r#"{{"file":{arg},"start":{seed},"end":0,"line":1,"col":1,"end_line":2,"end_col":3}}"#
            );
            let mut origin = if x & 8 == 0 {
                format!(r#"{{"kind":"inherited","node":{seed},"property":{arg}}}"#)
            } else {
                r#"{"kind":"default","owner":"css"}"#.to_owned()
            };
            if x & 128 != 0 {
                origin =
                    format!(r#"{{"kind":"token","name":{arg},"binding":{origin},"links":[]}}"#);
            }
            let text = match root {
                0 => {
                    format!(r#"[{{"node":{seed},"property":"x","value":{arg},"origin":{origin}}}]"#)
                }
                1 => format!(
                    r#"{{"node":{seed},"property":"p","value":{arg},"origin":{origin},"selection":null}}"#
                ),
                2 => origin,
                3 => [
                    "\"css\"",
                    "\"platform\"",
                    r#"{"css":null}"#,
                    r#""\u0063ss""#,
                ][x % 4]
                    .to_string(),
                4 => range,
                5 => format!(r#"{{"candidates":[],"winner":{seed},"inputs":[]}}"#),
                6 => format!(
                    r#"{{"kind":"state","name":{arg},"value":{},"reads":[{arg}]}}"#,
                    x & 4 != 0
                ),
                _ => format!(
                    r#"{{"token":{arg},"applying":{range},"alias":{range},"dial":"d","declaration":{range},"kind":"d","value":"v"}}"#
                ),
            };
            input.clear();
            input.extend_from_slice(text.as_bytes());
            match i % 16 {
                0 => input.push(0xff),
                1 => input.truncate(x % text.len()),
                2 => input[x % text.len()] = (i / 16) as u8,
                3 => input[x % text.len()] = (x % 32) as u8,
                4 => input.extend_from_slice(b"\r\n \t"),
                5 => input.insert(0, b'\n'),
                6 => input.push(b']'),
                7 => {
                    input.remove(x % text.len());
                }
                _ => {}
            }
            let want = std::str::from_utf8(&input)
                .ok()
                .and_then(|s| reference::expected(root, s));
            let n = ffi::style_unpack(
                root, &input, &mut buf, &mut tape, &mut dst, &mut rows, &mut bytes,
            )
            .unwrap_or_else(|e| panic!("{root} {i} {input:?} {e:?}"));
            assert_eq!(n != 0, want.is_some(), "root {root} case {i}: {input:?}");
            if let Some(w) = want {
                let len = ffi::style_pack(&rows, n, &bytes, &mut stack, &mut dst).unwrap();
                assert_eq!(
                    &dst[..len as usize],
                    w.as_bytes(),
                    "root {root} case {i}: {input:?}"
                );
                accepted += 1;
            }
            total += 1;
        }
    }
    println!(
        "{total} generated style records matched ({accepted} accepted, {} refused)",
        total - accepted
    );
}

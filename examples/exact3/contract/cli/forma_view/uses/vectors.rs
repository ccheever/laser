fn use_vectors() {
    for names in [&[][..], &["a"], &["a", "b", "a"], &["b", "c", "a", "a"]] {
        for params in [&[][..], &["b", "a", "a"]] {
            for name in ["b", "a", "miss"] {
                let expected = names
                    .iter()
                    .position(|s| *s == name)
                    .map(|id| (id, params.iter().position(|s| *s == name)));
                vector(
                    29,
                    0,
                    use_adapter::lookup(name, names.iter().copied(), params.iter().copied()),
                    json!(expected),
                );
            }
        }
    }
    for reason in ["", "not found", "\n\"\\µ🦀"] {
        for phase in 1..=3 {
            let message = match phase {
                2 => format!("source map: {reason}"),
                _ => format!("the app does not build: {reason}"),
            };
            vector(
                30,
                phase,
                use_adapter::error(reason),
                json!({"message":message}),
            );
        }
    }
    for (token, aliases, files, digest, sites) in [
        ("", json!([]), json!([]), Value::Null, json!([])),
        (
            "icon.a",
            json!(["b", "c"]),
            json!({"a":"k"}),
            json!("abc"),
            json!([{"line":3}]),
        ),
        (
            "name\n",
            json!(["\n"]),
            json!(["漢"]),
            json!("\""),
            json!([null]),
        ),
    ] {
        let expected =
            json!({"token":token,"plan":digest,"sites":sites,"aliases":aliases,"files":files});
        vector(
            30,
            0,
            use_adapter::sites(token, aliases, files, digest, sites),
            expected,
        );
    }
}
fn generate_uses(limit: usize) {
    let mut seed = 1999u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    for i in 0..limit {
        let tag = (i % 256) as u8;
        let key = format!("icon.{}{}", char::from(tag), next());
        let other = format!("param.{}", next());
        let names = ["icon", key.as_str(), other.as_str(), "", key.as_str()];
        let icons = &names[..next() % 6];
        let params = &names[next() % 6..];
        let name = names[next() % 5];
        let expected = icons
            .iter()
            .position(|s| *s == name)
            .map(|id| (id, params.iter().position(|s| *s == name)));
        assert_eq!(
            use_adapter::lookup(name, icons.iter().copied(), params.iter().copied()).write(29, 0),
            json!(expected)
        );
        let phase = next() % 4;
        if phase == 0 {
            let aliases = json!(icons);
            let files = json!(params);
            let digest = json!(next());
            let sites = json!([name, other]);
            let expected =
                json!({"token":name,"plan":digest,"sites":sites,"aliases":aliases,"files":files});
            assert_eq!(
                use_adapter::sites(name, aliases, files, digest, sites).write(30, 0),
                expected
            );
        } else {
            let msg = if phase == 2 {
                format!("source map: {key}")
            } else {
                format!("the app does not build: {key}")
            };
            assert_eq!(
                use_adapter::error(&key).write(30, phase as u64),
                json!({"message":msg})
            );
        }
    }
    println!("{}", json!({"accepted":limit,"seed":1999}));
}

// Independent, bounded grammar. The reference CSS parser and cascade,
// name spelling, admission, and sort bodies come from the Rust checkout.
fn more_cases() {
    let mut seed = 0x6eb7b7u32;
    let mut draw = |max: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % max
    };
    let mut buf = vec![0u8; 65536];
    let names = [
        "foo", "foo.x", "é", "a-b", "1", "-", "_", "x", "x", "", "dark",
    ];
    let values = [
        "",
        "black",
        "red",
        " red !important",
        "var(--x)",
        "var(--x, red)",
        "var(--1)",
        "var(--x)+1",
        " \r\n \t",
        "';{}'",
        "light-dark(red,blue)",
        "/*a\nb*/red",
        "calc((1) + 2)",
        "\0",
        "\\;",
        "var(--x, 'a)')",
    ];
    let contexts = [
        ":root",
        "html",
        " :ROOT ",
        ".dark",
        "body",
        "[aria-dark]",
        "html",
        ":root",
    ];
    let paths = [
        "x",
        "y",
        "",
        ".json",
        "abc.json",
        "ß.json",
        "app.js",
        "sub/one.json",
        "é",
        "😀",
        "x.JSON",
        "z.JsOn",
        "a.b",
    ];
    let mut total = 0;
    for round in 0..1_000_000 {
        let mut css = String::new();
        for _ in 0..draw(4) + 1 {
            let dark = draw(3) == 0;
            if dark {
                css.push_str("@media (prefers-color-scheme: dark) {");
            }
            css.push_str(contexts[draw(contexts.len())]);
            css.push('{');
            for _ in 0..draw(4) + 1 {
                css.push_str("--");
                css.push_str(names[draw(names.len())]);
                css.push(':');
                css.push_str(values[draw(values.len())]);
                if draw(6) == 0 {
                    css.push_str(" ! IMPORtant");
                }
                css.push(';');
            }
            css.push('}');
            if dark {
                css.push('}');
            }
        }
        match round {
            0..=2 => css = format!(":root{{--x:{};}}", "a".repeat(4095 + round)),
            3..=5 => css = format!(":root{{--{}:x;}}", "a".repeat(250 + round)),
            6..=8 => {
                css = format!(
                    "{}:root{{--x:red;}}{}",
                    "a{\n".repeat(56 + round),
                    "}".repeat(56 + round)
                )
            }
            9..=11 => css = format!("{}{{--x:red;}}", "a".repeat(4086 + round)),
            _ => {}
        }
        let actual = sheet(css.as_bytes(), &mut buf).unwrap();
        let answer = cascade_answer(&css);
        assert_eq!(actual, answer.len() as i64, "{round} {css:?} {answer:?}");
        assert_eq!(
            &buf[..actual as usize],
            answer.as_bytes(),
            "{round} {css:?}"
        );

        let missing = draw(7) == 0;
        let mut files: Vec<(&str, &str)> = if missing {
            vec![("", values[draw(values.len())])]
        } else {
            (0..draw(12))
                .map(|_| (paths[draw(paths.len())], values[draw(values.len())]))
                .collect()
        };
        let fields = files.iter().flat_map(|&(n, v)| [n, v]).collect::<Vec<_>>();
        let actual = ffi::cli_fe_sources(&packet(missing as usize, 0, &fields), &mut buf).unwrap();
        if missing {
            files[0].0 = "source";
        }
        files.sort();
        assert!(actual >= 0, "{round} {fields:?}");
        let result = pairs(&buf[..actual as usize]).collect::<Vec<_>>();
        assert_eq!(result.len(), files.len(), "{round} {fields:?}");
        for (entry, want) in result.iter().zip(&files) {
            assert_eq!(
                (entry.1.as_str(), entry.2.as_str()),
                *want,
                "{round} {fields:?}"
            );
        }
        let kind = draw(4) as u32;
        let path = paths[draw(paths.len())].rsplit('/').next().unwrap();
        let len = 9998 + draw(4);
        let action = if kind == 1 {
            1
        } else if kind >= 2
            && Path::new(path)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        {
            if len >= 10000 {
                3
            } else {
                2
            }
        } else {
            0
        };
        assert_eq!(
            ffi::cli_fe_source_step(kind, len as u32, path.as_bytes()).unwrap(),
            action,
            "{round} {path:?}"
        );

        let spellings = [
            "foo",
            "a.b",
            "A-B",
            "-exact-secondary",
            "Secondary",
            "__proto__",
            "1",
            "1A",
            "param.h.Foo.1",
            "İ",
            "ß",
            "É",
            "aB",
            "a-b",
        ];
        let name = spellings[draw(spellings.len())];
        let other = spellings[draw(spellings.len())];
        let role = [None, Some("-exact-secondary"), Some("CanvasText")][draw(3)];
        let line = spellings[draw(spellings.len())];
        let all = draw(3) == 0;
        let mut inputs = vec![
            "app.forma",
            "admitted",
            if all { "" } else { "E" },
            line,
            "",
        ];
        let mut selected = Vec::new();
        for token in [name, other] {
            inputs.extend([
                token,
                "color",
                if role.is_some() { "R" } else { "" },
                role.unwrap_or_default(),
                "red",
                "",
                "",
                "",
                "",
            ]);
            if all || token.starts_with("param.") || exports_names(line, token, role) {
                selected.push(binding(token));
            }
        }
        let actual = ffi::cli_fe_selected(&packet(1, 1, &inputs), &mut buf).unwrap();
        let expected = admit_names(selected).err().unwrap_or_default();
        assert_eq!(actual, expected.len() as i64, "{round} {inputs:?}");
        assert_eq!(
            &buf[..actual as usize],
            expected.as_bytes(),
            "{round} {inputs:?}"
        );
        total += 1;
    }
    for byte in 0..=255u8 {
        if std::str::from_utf8(&[byte]).is_err() {
            assert_eq!(sheet(&[byte], &mut buf).unwrap(), -2);
        }
    }
    println!("{total} differential cases each for CSS read, source pairs, directory actions and generation admission");
}

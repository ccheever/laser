fn inspect_vectors() {
    assert_eq!(ffi::at_verify_next(2, true).unwrap(), 3);
    let mut buf = [0; 128];
    assert_eq!(
        ffi::at_verify_text(7, &mut buf).unwrap(),
        b"verify APK ZIP alignment\0-c\0-P\x0016\0-v\x004".len() as i64
    );
    assert_eq!(attribute("", "", ""), None);
    emit("attribute",b"","var slots: FixedArray[u64,1]=fixed_new()|return at_attribute(tree: s,element: s,name: s,edit spans: slots.as_mut_slice())== -1".into());
    let elem = "      E: application ";
    let key = "extractNativeLibs(0x010104ea)";
    let template = fixtures::manifest_tree("false");
    let line = template
        .lines()
        .find(|l| l.contains("extractNativeLibs"))
        .unwrap();
    for tree in [
        template.clone(),
        template.repeat(2),
        template.replace("false", "true"),
        template.replace(line, ""),
        template.replace(line, &format!("{line}\n{line}")),
        template.replace("false", ""),
        template.replace('\n', "\r\n"),
        template.replace("A: ", " A: "),
        "".into(),
    ] {
        assert_eq!(native_extraction(&tree), adapted::native_extraction(&tree));
        let result = attribute(&tree, elem, key);
        assert_eq!(result, adapted::attribute(&tree, elem, key));
        let n = result.as_ref().map_or(-1, |v| v.len() as i64);
        let mut body=format!("var spans: FixedArray[u64,4]=fixed_new()|return at_attribute(tree: s,element: b{elem:?},name: b{key:?},edit spans: spans.as_mut_slice())=={n}");
        if let Some(values) = result {
            for (i, v) in values.iter().enumerate() {
                let start = v.as_ptr() as usize - tree.as_ptr() as usize;
                let span = ((start as u64) << 32) | (start + v.len()) as u64;
                body += &format!(" and spans[{i}]=={span}");
            }
        }
        emit("attribute", tree.as_bytes(), body);
    }
    let (badge, _) = fixtures::badging(31).unwrap();
    let package = "com.exact.hello";
    let activity = "com.exact.hello.MainActivity";
    for text in [
        badge.clone(),
        badge.replace("36", "35"),
        badge.replace("'31'", "31"),
        badge.replace("MainActivity", "Old"),
        badge.repeat(2),
        badge.clone() + "application-debuggable\n",
        badge.replace('\n', "\r\n"),
        String::new(),
    ] {
        assert_eq!(
            ffi::at_badging(text.as_bytes(), 0).unwrap(),
            ffi::at_launch(
                text.as_bytes(),
                package.as_bytes(),
                activity.as_bytes(),
                31,
                36
            )
            .unwrap()
        );
        assert_eq!(adapted::product_badge(&text,0),ffi::at_badging(text.as_bytes(),0).unwrap());
        let result = launchable(&text, package, 31, 36, activity);
        assert_eq!(
            result,
            adapted::launchable(&text, package, 31, 36, activity)
        );
        let status = result
            .err()
            .map(|e| {
                [
                    "package",
                    "minSdk",
                    "targetSdk",
                    "launchable Activity",
                    "release APK",
                ]
                .iter()
                .position(|p| e.starts_with(p))
                .unwrap()
                    + 1
            })
            .unwrap_or(0);
        emit("badge",text.as_bytes(),format!("return at_launch(badge: s,package: b{package:?},activity: b{activity:?},minimum: 31,target: 36)=={status}"));
    }
    for s in [
        "",
        " \t\u{2002}",
        "0000 T safe",
        "123 U bad",
        "ZZ T ignore",
        "A1 T x y",
        "1 T Java_exact_android_DynamicPaletteNative_setDynamicPalette",
        "0 w Java_exact_android_DynamicPaletteNative_unused",
        "f W Java_exact_android_DynamicPaletteNative_setDynamicPalette",
        "a\nDEV_DRIVER p\r\nnext",
        "exact_runner::runner::modules::agent::",
        "AgentDriver",
        "x\nlibNaGa\r\n",
        "4naga",
        "naga::module",
        "exact_session::serve",
    ] {
        let mut body = "return true".to_owned();
        for expected in [false, true] {
            let result = check_dynamic_colour_symbols(expected, s);
            assert_eq!(result, adapted::check_dynamic_colour_symbols(expected, s));
            let status = result
                .err()
                .map(|e| {
                    ["zero parseable", "missing exported", "leaked"]
                        .iter()
                        .position(|p| e.contains(p))
                        .unwrap()
                        + 1
                })
                .unwrap_or(0);
            body += &format!(" and at_dynamic(s:,expected: {expected})=={status}");
            let result = if expected {
                no_naga_symbols(s)
            } else {
                no_driver(s)
            };
            assert_eq!(
                result,
                if expected {
                    adapted::no_naga_symbols(s)
                } else {
                    adapted::no_driver(s)
                }
            );
            let span = result
                .err()
                .map(|e| {
                    if e.contains("is empty") {
                        return 1u64 << 32;
                    }
                    let line = s
                        .lines()
                        .find(|l| e.contains(&format!("symbol {l};")))
                        .unwrap();
                    let start = line.as_ptr() as usize - s.as_ptr() as usize;
                    ((start as u64) << 32) | (start + line.len()) as u64
                })
                .unwrap_or(0);
            body += &format!(" and at_forbidden(s:,naga: {expected})=={span}");
        }
        emit("symbols", s.as_bytes(), body);
    }
    let source = include_str!(env!("AT_VERIFY"));
    let names: Vec<_> = source
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("\"Java_")
                .map(|s| format!("Java_{}", s.trim_end_matches("\",")))
        })
        .collect();
    assert_eq!(names.len(), 28);
    for delivery in [false, true] {
        let mut allowed = if delivery {
            names.clone()
        } else {
            names[19..].to_vec()
        };
        allowed.sort();
        let bytes = allowed.join("\0");
        emit("expected_names",bytes.as_bytes(),format!("var dst: FixedArray[u8,{}]=fixed_new()|return at_export_names(delivery: {delivery},edit dst: dst.as_mut_slice())=={} and dst.as_slice().eq_at(0,s)",bytes.len(),bytes.len()));
    }
    let core = names[19..].join("\n");
    for text in [
        core.clone(),
        core.replace('\n', "\u{3000}T\r\n"),
        core.replace('\n', "\u{0085}Z\n"),
        core.replace('\n', "\u{200b}Z\n"),
        names.join("\n"),
        core.clone() + "\n" + &names[20],
        core.replace('\n', " T\r\n"),
        String::new(),
    ] {
        for delivery in [false, true] {
            assert_eq!(exports(&text, delivery), adapted::exports(&text, delivery));
            let ok = exports(&text, delivery).is_ok();
            assert_eq!(ok, ffi::at_exports(text.as_bytes(), delivery).unwrap());
            emit(
                "exports",
                text.as_bytes(),
                format!("return at_exports(s:,delivery: {delivery})=={ok}"),
            );
        }
    }
    let markers = include_str!(env!("AT_HYBRID"))
        .split("for needle in [")
        .nth(1)
        .unwrap()
        .split("] {")
        .next()
        .unwrap();
    for (i, line) in markers
        .lines()
        .filter_map(|l| l.trim().strip_prefix("b\""))
        .enumerate()
    {
        let needle = line.split('"').next().unwrap();
        assert!(no_wgsl_payload(needle.as_bytes()).is_err());
        assert_eq!(adapted::shader_marker(needle.as_bytes()),(i+1) as u32);
        emit(
            "marker",
            needle.as_bytes(),
            format!("return at_wgsl(s)=={}", i + 1),
        );
        let data = format!("prefix {needle} suffix");
        assert!(no_wgsl_payload(data.as_bytes()).is_err());
        emit(
            "marker",
            data.as_bytes(),
            format!("return at_wgsl(s)=={}", i + 1),
        );
    }
    for input in [
        "ignored\nVerified using v2 scheme: true",
        "Verified using v2 scheme: true",
        "Verified using v3 scheme: true\r\n",
        "Verified using v3.1 scheme (signature): true",
        "Verified using v1 scheme: true",
        "Verified using v2 scheme: false",
        "Verified using v2 scheme: true\r",
        "",
    ] {
        let ok = signature_scheme(input);
        assert_eq!(adapted::signed_scheme(input),ok);
        emit(
            "scheme",
            input.as_bytes(),
            format!("return at_scheme(s)=={ok}"),
        );
    }
}

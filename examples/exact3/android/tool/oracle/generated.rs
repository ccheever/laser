fn generated_cases() {
    use std::os::unix::ffi::OsStrExt;
    let mut seed = 0xfbb1_0057u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize
    };
    let mut bin = fixtures::elf(16384);
    let mut apk = fixtures::archive(0, 16384, true);
    let (_, cd, _) = directory(&apk).unwrap();
    let original = fixtures::manifest_tree("false");
    let (badge, _) = fixtures::badging(31).unwrap();
    let package = "com.exact.hello";
    let activity = "com.exact.hello.MainActivity";
    let elem = "      E: application ";
    let key = "extractNativeLibs(0x010104ea)";
    let mut count = 0;
    let lines = ["\n", "\r\n", "\r", "", "\n\n", "\n\t"];
    let options = [
        "--app-dir",
        "--package",
        "--expect-world",
        "--unstripped-android",
        "--unstripped-surface",
        "--no-world",
        "--expect-native-views",
        "--no-native-views",
        "--unknown",
        "",
        "\0",
    ];
    let parts = ["T", "U", "W", "w", "\r\n", "", "\t", " ", "π"];
    let forbidden = [
        "AgentDriver",
        "DEV_DRIVER",
        "naga::",
        "NaGa",
        "4naga",
        "exact_session::serve",
        "Java_exact_android_DynamicPaletteNative_setDynamicPalette",
        "Java_exact_android_DynamicPaletteNative_unused",
        "foo",
    ];
    for i in 0..1_000_000 {
        let n = next();
        let sep = lines[next() % lines.len()];
        let symbol = format!(
            "{n:x} {} {}{sep}{}",
            parts[next() % parts.len()],
            forbidden[next() % forbidden.len()],
            parts[next() % parts.len()]
        );
        let expected = n % 2 == 0;
        assert_eq!(
            check_dynamic_colour_symbols(expected, &symbol),
            adapted::check_dynamic_colour_symbols(expected, &symbol),
            "{symbol:?}"
        );
        assert_eq!(
            no_driver(&symbol),
            adapted::no_driver(&symbol),
            "{symbol:?}"
        );
        assert_eq!(
            no_naga_symbols(&symbol),
            adapted::no_naga_symbols(&symbol),
            "{symbol:?}"
        );
        assert_eq!(
            exports(&symbol, expected).is_ok(),
            ffi::at_exports(symbol.as_bytes(), expected).unwrap(),
            "{symbol:?}"
        );
        let version = [
            "+17",
            "16",
            "17",
            "4294967295",
            "4294967296",
            "",
            "-1",
            " 17",
            "0",
            "99",
        ][next() % 10];
        let release = format!(
            "JAVA_VERSION=\"{version}{}{n}{sep}JAVA_VERSION=\"17\"",
            [".", "-", "\"", "", "\0"][next() % 5]
        );
        assert_eq!(
            selectors::jdk(&release),
            ffi::at_jdk(release.as_bytes()).unwrap(),
            "{release:?}"
        );
        let mut name = format!("libstd-{n}.rlib").into_bytes();
        if i % 3 != 0 {
            let j = next() % name.len();
            name[j] = i as u8;
        }
        assert_eq!(
            selectors::stdlib(std::ffi::OsStr::from_bytes(&name)),
            ffi::at_std(&name).unwrap(),
            "{name:?}"
        );
        let path = format!("a/{n}.apk");
        let mut args = vec![path.as_str()];
        for _ in 0..next() % 12 {
            args.push(options[next() % options.len()]);
        }
        args_case(&args, false);
        let scheme = format!(
            "x{sep}Verified using v{} scheme{}: {}{sep}{n}",
            next() % 5,
            ["", " (test)", "x"][next() % 3],
            ["true", "false", ""][next() % 3]
        );
        assert_eq!(
            signature_scheme(&scheme),
            ffi::at_scheme(scheme.as_bytes()).unwrap(),
            "{scheme:?}"
        );
        assert_eq!(
            exports(&symbol, expected),
            adapted::exports(&symbol, expected),
            "{symbol:?}"
        );
        let mut xml = original.clone();
        let j = next() % xml.len();
        xml.insert_str(
            j,
            ["\r", "\n", " ", "\0", "E: ", "A: ", "Σ", &path][next() % 8],
        );
        assert_eq!(
            attribute(&xml, elem, key),
            adapted::attribute(&xml, elem, key),
            "{xml:?}"
        );
        assert_eq!(
            native_extraction(&xml),
            adapted::native_extraction(&xml),
            "{xml:?}"
        );
        let mut b = badge.clone();
        b.insert_str(
            next() % b.len(),
            ["\r", "\n", "application-debuggable", "\0", &path][next() % 5],
        );
        assert_eq!(
            launchable(&b, package, 31, 36, activity),
            adapted::launchable(&b, package, 31, 36, activity),
            "{b:?}"
        );
        let mut marker = [
            "@vertex",
            "@workgroup_size",
            "var<storage",
            "@group(",
            "fn vs_main",
        ][next() % 5]
            .as_bytes()
            .to_vec();
        marker.insert(next() % (marker.len() + 1), n as u8);
        assert_eq!(
            no_wgsl_payload(&marker).is_ok(),
            ffi::at_wgsl(&marker).unwrap() == 0,
            "{marker:?}"
        );
        let h = next() % (bin.len() - 1);
        assert_eq!(half(&bin, h), adapted::half(&bin, h));
        let j = next() % bin.len();
        bin[j] ^= i as u8;
        assert_eq!(elf(&bin), adapted::elf(&bin), "{bin:?}");
        bin[j] ^= i as u8;
        let j = match i % 3 {
            0 => cd - 32 + next() % 32,
            1 => cd + next() % 64,
            _ => apk.len() - 22 + next() % 22,
        };
        apk[j] ^= n as u8;
        assert_eq!(
            directory_in_range(&apk, 1, 6),
            adapted::directory_in_range(&apk, 1, 6),
            "{j} {n}"
        );
        assert_eq!(signature(&apk, cd), adapted::signature(&apk, cd), "{j} {n}");
        fn fields((e, k): (Entry<'_>, usize)) -> (&str, u16, usize, &[u8], usize) {
            (e.name, e.method, e.uncompressed_len, e.data, k)
        }
        assert_eq!(
            entry(&apk, cd, &apk[cd..]).map(fields),
            adapted::entry(&apk, cd, &apk[cd..]).map(fields),
            "{j} {n}"
        );
        apk[j] ^= n as u8;
        count += 1;
    }
    for key in [
        "half",
        "extraction",
        "dynamic",
        "driver",
        "naga",
        "exports",
        "jdk",
        "stdlib",
        "hybrid_args",
        "scheme",
        "attribute",
        "launchable",
        "wgsl",
        "elf",
        "directory",
        "signature",
        "entry",
    ] {
        eprintln!("COUNT {key} {count}");
    }
}

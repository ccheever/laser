pub fn cases() {
    for s in [
        "",
        "foo",
        "JAVA_VERSION=\"16.9.1\"",
        "JAVA_VERSION=\"17\"",
        "JAVA_VERSION=\"21-ea\"",
        "foo\r\nJAVA_VERSION=\"18.0.2\"\r\n",
        "JAVA_VERSION=\"17\r",
        "JAVA_VERSION=\"17\r\n",
        "JAVA_VERSION=\"+17",
        "JAVA_VERSION=\" 18",
        "JAVA_VERSION=\"x\"\nJAVA_VERSION=\"17\"",
        "JAVA_VERSION=\"4294967296",
        "JAVA_VERSION=\"4294967295",
        "JAVA_VERSION=\"16a",
        "JAVA_VERSION=\"017",
        "JAVA_VERSION=\"\"",
        " java_version=\"21\"",
        "JAVA_VERSION=\"-17",
        "JAVA_VERSION=\"17.",
    ] {
        let ok = jdk(s);
        assert_eq!(ffi::at_jdk(s.as_bytes()).unwrap(), ok);
        emit("jdk", s.as_bytes(), format!("return at_jdk(s)=={ok}"));
    }
    for name in [
        "libstd-a.rlib",
        "libstd-.rlib",
        "libstd.rlib",
        ".rlib",
        "libstd-x",
        "libstd-x.RLIB",
        "libstd-🦀.rlib",
    ] {
        let ok = stdlib(OsStr::new(name));
        emit("stdlib", name.as_bytes(), format!("return at_std(s)=={ok}"));
    }
    for name in ["hello", "reference", "game", "Hello", ""] {
        let id = product(OsStr::new(name)).map_or(2, |p| p as u32);
        emit(
            "command_product",
            name.as_bytes(),
            format!("return at_product(s)=={id}"),
        );
    }
    for (version, hash) in [("1", "a"), ("1", "b"), ("2", "a"), ("2", "b")] {
        let mut libs = Libraries::default();
        let pin = |v: &str, d: &str| Pin {
            module: "M".into(),
            version: v.into(),
            digest: d.into(),
            via: "SDK".into(),
        };
        libs.merge("p", pin("1", "a")).unwrap();
        let result = libs.merge("q", pin(version, hash));
        let code = if result.is_ok() { 0 } else { 2 };
        assert_eq!(libs.pins["M"].via, "p -> SDK");
        emit("pin",hash.as_bytes(),format!("return at_merge_pin(known: true,version: b\"1\",digest: b\"a\",candidate: b{version:?},hash: s)=={code}"));
    }
    let root = std::env::temp_dir().join(format!("gradle-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    std::fs::create_dir(root.join("gradle")).unwrap();
    for mask in 0..16 {
        let mut steps = String::from("var req=at_gradle(request: 0,ok: true)");
        for (i, name) in [
            "gradle.lockfile",
            "gradle/verification-metadata.xml",
            "build.gradle",
            "build.gradle.kts",
        ]
        .iter()
        .enumerate()
        {
            let yes = (mask & (1 << i)) != 0;
            if yes {
                std::fs::write(root.join(name), b"").unwrap()
            } else if root.join(name).exists() {
                std::fs::remove_file(root.join(name)).unwrap()
            }
            steps += &format!("|if req=={}: req=at_gradle(request: req,ok: {yes})", i + 1);
        }
        let code = match gradle(&root) {
            Ok(()) => 5,
            Err(e) if e.contains("gradle.lockfile") => 11,
            Err(e) if e.contains("verification-metadata") => 12,
            Err(e) if e.contains("Gradle library") => 14,
            _ => unreachable!(),
        };
        emit("gradle", &[mask], format!("{steps}|return req=={code}"))
    }
    std::fs::remove_dir_all(root).unwrap();
}

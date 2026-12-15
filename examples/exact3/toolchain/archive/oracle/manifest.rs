use super::*;
pub fn compare(m: &Manifest, host: Option<&str>, emit: bool) -> bool {
    let result = match host {
        Some(t) => validate_manifest(m, t),
        None => validate_manifest_structure(m),
    };
    let expected = result.err().map(|e| (e.code, e.reason, e.remedy));
    assert_eq!(
        driver::validate(m, host)
            .err()
            .map(|e| (e.code, e.reason, e.remedy)),
        expected,
        "{m:?}, host {host:?}"
    );
    if emit {
        let keys = m.files.keys().collect::<Vec<_>>();
        let parts = m
            .parts
            .iter()
            .map(|(k, p)| (k, &p.sha256, p.archive_bytes))
            .collect::<Vec<_>>();
        println!(
            "{}",
            json!([
                "manifest",
                m.version,
                m.component as u32,
                m.target,
                host,
                m.commit,
                keys,
                parts,
                expected
            ])
        );
    }
    expected.is_none()
}
fn base(c: Component, target: &str) -> Manifest {
    let mut m = manifest_files(&[
        component_entry(c, target),
        "lib/wasm32-unknown-unknown/libexact_plan.rlib",
    ]);
    m.component = c;
    m.target = target.to_owned();
    m
}
pub fn fixed() {
    let win = Target::WindowsX64.tag();
    let linux = Target::LinuxX64.tag();
    let lib = "lib/wasm32-unknown-unknown/libexact_plan.rlib";
    for c in std::iter::once(Component::Core).chain(
        ALLOWED_PARTS
            .iter()
            .map(|s| Component::from_part_name(s).unwrap()),
    ) {
        for target in Target::ALL.iter().map(|v| v.tag()).chain([
            "any",
            "aarch64-apple-ios",
            "aarch64-apple-ios-sim",
            "aarch64-linux-android",
            "unknown",
        ]) {
            let mut m = base(c, target);
            compare(&m, None, true);
            compare(&m, Some(linux), true);
            if c.validate_pack_target(target).is_ok() {
                m.files.remove(component_entry(c, target));
                compare(&m, None, true);
            }
        }
    }
    for host in [
        "",
        "unknown",
        "any",
        "aarch64-apple-ios",
        "\n\tλ",
        "aarch64-linux-android",
    ] {
        compare(&base(Component::Core, "invalid"), Some(host), true);
    }
    for target in ["", "λ", "x\u{0001}A\u{301}", "\\\"\r\t😀", &"x".repeat(300)] {
        compare(&base(Component::Core, target), None, true);
    }
    for alias in [
        "Bin/EXACT-shadow.exe",
        "manifest.JSON",
        "aux.txt",
        "dir./bad",
        "BIN",
        "BIN/EXACT.EXE",
        "bin/exact-",
        "bin/exact-X",
        "BIN/Exact-x",
        "bin/exact",
        "",
    ] {
        for target in [win, linux] {
            let mut m = base(Component::Core, target);
            m.files.insert(
                alias.to_owned(),
                m.files[component_entry(Component::Core, target)].clone(),
            );
            compare(&m, Some(target), true);
            m.version = 0;
            compare(&m, None, true);
        }
    }
    for c in [Component::Core, Component::WebBake] {
        let mut m = base(c, linux);
        m.files.remove(lib);
        compare(&m, None, true);
        for version in [0, 1, 2, 3, u32::MAX] {
            let mut m = base(c, linux);
            m.version = version;
            compare(&m, None, true);
        }
        for (len, byte) in [
            (39, "0"),
            (40, "0"),
            (41, "0"),
            (40, "f"),
            (40, "F"),
            (40, "g"),
        ] {
            let mut m = base(c, linux);
            m.commit = byte.repeat(len);
            compare(&m, None, true);
        }
        for key in ALLOWED_PARTS.iter().copied().chain([
            "core",
            "",
            "Javascript",
            "javascriptx",
            "unknown",
            "web-BAKE",
        ]) {
            let mut m = base(c, linux);
            m.parts.insert(
                key.into(),
                Part {
                    sha256: "a".repeat(64),
                    archive_bytes: 1,
                },
            );
            compare(&m, None, true);
        }
    }
    for size in [0, 1, LIMIT - 1, LIMIT, LIMIT + 1, u64::MAX] {
        for (len, b) in [(63, "0"), (64, "a"), (65, "0"), (64, "A"), (64, "g")] {
            let mut m = base(Component::Core, win);
            for key in ["javascript", "web-motion", "debug-symbols"] {
                m.parts.insert(
                    key.into(),
                    Part {
                        sha256: "f".repeat(64),
                        archive_bytes: LIMIT,
                    },
                );
            }
            m.parts.insert(
                "managed-rust".into(),
                Part {
                    sha256: b.repeat(len),
                    archive_bytes: size,
                },
            );
            compare(&m, Some(win), true);
        }
    }
}
pub fn random(next: &mut impl FnMut() -> u64) -> bool {
    let c = Component::from_part_name(
        [
            "core",
            "browser",
            "web-bake",
            "javascript",
            "ios-host",
            "android-host",
            "debug-symbols",
            "web-motion",
            "core",
            "core",
        ][next() as usize % 10],
    )
    .unwrap();
    let target = match c {
        Component::IosHost => "aarch64-apple-ios",
        Component::AndroidHost => "aarch64-linux-android",
        Component::DebugSymbols | Component::WebMotion => "any",
        _ => Target::ALL[next() as usize % 4].tag(),
    };
    let mut m = base(c, target);
    let mut host = None;
    match next() % 16 {
        0 => m.version = next() as u32,
        1 => m.commit = format!("{:040x}", next()).replace('0', "F"),
        2 => {
            m.files.remove(component_entry(c, target));
        }
        3 => {
            m.files
                .remove("lib/wasm32-unknown-unknown/libexact_plan.rlib");
        }
        4 => {
            m.target = ["any", "???", "aarch64-apple-ios", "x86_64-pc-windows-msvc"]
                [next() as usize % 4]
                .into();
        }
        5 => host = Some("unknown"),
        6 | 7 => host = Some(Target::ALL[next() as usize % 4].tag()),
        8 => {
            let k = [
                "bin/exact-foo",
                "NUL",
                "bin",
                "bin/exact",
                "bin/exAct.exe",
                "MANIFEST.JSON",
                "bin/exact-",
                "bin/exac",
            ][next() as usize % 8];
            m.files
                .insert(k.to_owned(), m.files.values().next().unwrap().clone());
        }
        9..=12 => {
            for _ in 0..1 + next() % 4 {
                let size = [0, 1, LIMIT, LIMIT + 1, next() % LIMIT, next()][next() as usize % 6];
                let key = ALLOWED_PARTS[next() as usize % ALLOWED_PARTS.len()];
                let sha256 = format!("{:064x}", next());
                m.parts.insert(
                    key.into(),
                    Part {
                        sha256,
                        archive_bytes: size,
                    },
                );
            }
        }
        _ => m.commit = format!("{:040x}", next()),
    }
    compare(&m, host, false)
}

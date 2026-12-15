include!("admission.rs");

pub fn admissions() {
    use exact_toolchain::{Component, File, Manifest, Target};
    let stamp = |bytes, mode| Stamp {
        bytes,
        mode,
        modified: (1, -1),
        changed: (7, 3),
        device: 1,
        inode: 2,
    };
    for case in 0..16 {
        let mut m = Manifest {
            version: 1,
            commit: "abc".into(),
            target: Target::LinuxX64.tag().into(),
            component: Component::Core,
            parts: Default::default(),
            files: Default::default(),
        };
        let mut files = BTreeMap::new();
        for (name, size, exec) in [("a", 11, false), ("b/λ", 37, true), ("p", 88, false)] {
            files.insert(
                name.to_owned(),
                stamp(size, if exec { 0o755 } else { 0o644 }),
            );
            m.files.insert(
                name.to_owned(),
                File {
                    sha256: "0".repeat(64),
                    bytes: size,
                    executable: exec,
                },
            );
        }
        let mode = if case == 2 || case == 11 {
            0o710
        } else {
            0o600
        };
        match case {
            0..=2 => {}
            3 => {
                files.remove("b/λ");
            }
            4 => {
                files.insert("x".into(), stamp(1, 1));
            }
            5 => {
                files.remove("a");
                files.insert("x".into(), stamp(0, 0));
            }
            6 => files.get_mut("p").unwrap().bytes += 1,
            7 => files.get_mut("b/λ").unwrap().mode = 0o666,
            8 => files.get_mut("a").unwrap().mode = 0o001,
            9 => {
                files.get_mut("b/λ").unwrap().mode = 0;
                files.get_mut("b/λ").unwrap().bytes = 0;
            }
            10 => {
                files.get_mut("a").unwrap().mode = 1;
                files.get_mut("p").unwrap().bytes = 2;
            }
            11 | 12 => {
                files.clear();
            }
            13 => {
                m.files.clear();
                files.clear();
            }
            14 => {
                m.target = Target::WindowsX64.tag().into();
                files.get_mut("b/λ").unwrap().mode = 0;
            }
            _ => {
                m.files.get_mut("a").unwrap().bytes = u64::MAX;
            }
        }
        let a = key_tape(&files);
        let b = key_tape(&m.files);
        let actual: Vec<_> = files
            .values()
            .flat_map(|s| [s.bytes, s.mode as u64])
            .collect();
        let wanted: Vec<_> = m
            .files
            .values()
            .flat_map(|s| [s.bytes, s.executable as u64])
            .collect();
        let present = case != 1;
        if present {
            files.insert("manifest.json".into(), stamp(123, mode));
        }
        let copy = serde_json::from_slice(&serde_json::to_vec(&files).unwrap()).unwrap();
        let view = |v: Result<BTreeMap<String, Stamp>>| v.map_err(|e| (e.code, e.reason, e.remedy));
        let stock = view(listed(files, &m));
        assert_eq!(stock, view(cache_listed(copy, &m)), "listed {case}");
        let tag = crate::xtc::xtc_cache_listed(
            present,
            mode,
            true,
            m.target.as_bytes(),
            &a,
            &b,
            &actual,
            &wanted,
        )
        .unwrap();
        let reason = stock.err().map(|(code, text, remedy)| {
            assert_eq!(code, "toolchain.manifest-mismatch");
            assert!(remedy.is_none());
            text
        });
        println!(
            "{}",
            json!(["listed", present, mode, m.target, a, b, actual, wanted, tag, reason])
        );
    }
    for (name, what, tag) in [
        ("manifest.json", "bad entry", 0),
        ("δ/x", "", 5),
        ("manifest.json", "expected value at line 1 column 2", 6),
    ] {
        let raw = match tag {
            0 => differs(name, what),
            5 => differs(name, "differs in bytes"),
            _ => unread(Path::new(name), what),
        };
        let k = difference(name, what, tag);
        assert_eq!(
            (raw.code, &raw.reason, raw.remedy),
            (k.code, &k.reason, k.remedy)
        );
        println!("{}", json!(["difference", name, what, tag, raw.reason]));
    }
}

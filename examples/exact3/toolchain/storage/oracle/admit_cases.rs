// The original private functions below come from the pin. Both runs see
// the same directories. No install, rewrite or timestamp change occurs
// between the observations.
use exact_toolchain::{digest, release, Component, Manifest, Target};
include!("admit_driver.rs");

pub fn admit_pairs() -> usize {
    use std::os::unix::fs::PermissionsExt;
    let root = Path::new("admit-cache");
    let leaf = root.join("bin/exact");
    let target = Target::LinuxX64.tag();
    let mut pairs = 0;
    for case in 0..20 {
        if root.exists() {
            fs::remove_dir_all(root).unwrap();
        }
        fs::create_dir_all(root.join("bin")).unwrap();
        let mut m = Manifest {
            version: 2,
            commit: "a".repeat(40),
            target: target.into(),
            component: Component::Core,
            parts: Default::default(),
            files: Default::default(),
        };
        for (name, text, executable) in [("bin/exact", "abcd", true), ("readme", "hello", false)] {
            fs::write(root.join(name), text).unwrap();
            fs::set_permissions(
                root.join(name),
                fs::Permissions::from_mode(if executable { 0o755 } else { 0o644 }),
            )
            .unwrap();
            m.files.insert(
                name.into(),
                exact_toolchain::File {
                    sha256: digest(text.as_bytes()),
                    executable,
                    bytes: text.len() as u64,
                },
            );
        }
        if case == 7 {
            m.version = 0;
        }
        let data = if case == 6 {
            b"{bad".to_vec()
        } else {
            serde_json::to_vec(&m).unwrap()
        };
        let manifest_path = root.join("manifest.json");
        fs::write(&manifest_path, &data).unwrap();
        let mut files = BTreeMap::new();
        stamps(root, root, &mut files).unwrap();
        let mut marker = Complete::verified("pin", 42, digest(&data), files);
        let marker_path = root.join(".complete.json");
        match case {
            1 => marker.hash.push('!'),
            2 => marker.manifest_sha256 = None,
            3 => marker.manifest_sha256 = Some("0".repeat(64)),
            4 => fs::remove_file(&manifest_path).unwrap(),
            5 => fs::write(&manifest_path, b"other").unwrap(),
            8 => fs::remove_file(&leaf).unwrap(),
            9 => fs::write(&leaf, b"abce").unwrap(),
            10 => fs::write(root.join("readme"), b"world").unwrap(),
            11 => fs::write(&leaf, b"short").unwrap(),
            12 => fs::set_permissions(&leaf, fs::Permissions::from_mode(0o644)).unwrap(),
            13 => fs::write(root.join("other"), []).unwrap(),
            14 => symlink("readme", root.join("link")).unwrap(),
            15 => fs::set_permissions(&manifest_path, fs::Permissions::from_mode(0o700)).unwrap(),
            16 => marker.files.get_mut("readme").unwrap().changed.1 ^= 100,
            _ => {}
        }
        match case {
            17 => {}
            18 => fs::write(&marker_path, b"oops").unwrap(),
            _ => fs::write(&marker_path, serde_json::to_vec(&marker).unwrap()).unwrap(),
        }
        let target = if case == 19 {
            Target::WindowsX64.tag()
        } else {
            target
        };
        let view = |x: Result<Option<Complete>>| {
            x.map(|c| c.map(|v| serde_json::to_vec(&v).unwrap()))
                .map_err(|e| (e.code, e.reason, e.remedy))
        };
        let stock = view(without_archive(root, "pin", target));
        let other = view(cache_admit(root, "pin", target));
        assert_eq!(stock, other, "without archive {case}");
        if case == 0 || case == 16 {
            assert!(matches!(stock, Ok(Some(_))))
        }
        if matches!(case, 1 | 2 | 18) {
            assert!(matches!(stock, Ok(None)))
        }
        if matches!(case, 3..=15 | 17 | 19) {
            assert!(stock.is_err(), "{case}");
        }
        pairs += 1;
        // Compare the fast path separately. In this harness the stock
        // functions also supply the raw metadata and marker to the bridge.
        let kfast = (|| -> Result<bool> {
            let Some(m) = cache_read_marker(root)? else {
                return Ok(false);
            };
            let mut f = BTreeMap::new();
            cache_walk(root, false, &mut f)?;
            key_result(
                crate::xtc::xtc_cache_names(&key_tape(&f), &key_tape(&m.files)).unwrap(),
                &key_tape(&f),
                &key_tape(&m.files),
            )?;
            Ok(crate::xtc::xtc_cache_fast(
                m.hash.as_bytes(),
                b"pin",
                &stamp_words(&m.files),
                &stamp_words(&f),
            )
            .unwrap())
        })();
        let view = |v: Result<bool>| v.map_err(|e| (e.code, e.reason, e.remedy));
        assert_eq!(view(fast(root, "pin")), view(kfast), "fast {case}");
        pairs += 1;
    }
    fs::remove_dir_all(root).unwrap();
    pairs
}

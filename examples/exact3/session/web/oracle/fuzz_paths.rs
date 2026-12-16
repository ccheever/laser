mod paths {
    use super::k;
    use std::os::unix::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    include!("paths.rs");

    pub fn exercise(count: u32) -> u32 {
        let mut seed = 0x5715b1249ac418c0u64;
        let mut source = 0;
        let mut raw = [0; 32];
        for i in 0..count {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            for (n, c) in raw.iter_mut().enumerate() {
                *c = b"././ab/\xff"[(seed.rotate_left(n as u32 * 2) & 7) as usize];
            }
            let path = |s: &[u8]| PathBuf::from(std::ffi::OsStr::from_bytes(s));
            let a = path(&raw[..(seed & 31) as usize]);
            let b = path(&raw[16..16 + ((seed >> 8) & 15) as usize]);
            let file = ["", "../x", ".", "a/b", "/a", "//a", "x//y", "好"][i as usize % 8];
            let joined = joined(&a, file);
            assert_eq!(
                joined.as_os_str().as_bytes(),
                a.join(file).as_os_str().as_bytes()
            );
            let target = match (seed >> 16) % 5 {
                0 => None,
                1 => Some(a.as_path()),
                2 => Some(b.as_path()),
                _ => Some(joined.as_path()),
            };
            assert_eq!(
                selected_path(target, &a),
                target == Some(a.as_path()),
                "{target:?} {a:?}"
            );
            let mut items = vec![
                (a.clone(), "a".into()),
                (b.clone(), "b".into()),
                (joined.clone(), "c".into()),
                (a.clone(), "d".into()),
            ];
            if target.is_none() {
                items.truncate(((seed >> 22) % 5) as usize);
            }
            let actual = overlays(items.clone(), target, "new");
            let expected = if let Some(path) = target {
                source += 1;
                let text = items
                    .iter_mut()
                    .find(|(source, _)| *source == path)
                    .unwrap();
                text.1.clone_from(&"new".to_owned());
                items
            } else {
                items.into_iter().skip(1).collect()
            };
            assert_eq!(actual, expected, "{target:?}");
        }
        assert!(source > 0 && source < count);
        source
    }
}

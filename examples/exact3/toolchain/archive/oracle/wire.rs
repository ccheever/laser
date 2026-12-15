use super::*;
fn compare(m: &Manifest, emit: bool) {
    let expected = serde_json::to_vec(m).unwrap();
    assert_eq!(driver::encode(m).unwrap(), expected, "{m:?}");
    if emit {
        let files = m
            .files
            .iter()
            .map(|(name, f)| (name, &f.sha256, f.bytes, f.executable))
            .collect::<Vec<_>>();
        let parts = m
            .parts
            .iter()
            .map(|(name, p)| (name, &p.sha256, p.archive_bytes, false))
            .collect::<Vec<_>>();
        println!(
            "{}",
            json!([
                "wire",
                m.version,
                m.component as u32,
                m.commit,
                m.target,
                files,
                parts,
                String::from_utf8(expected).unwrap()
            ])
        );
    }
}
pub fn fixed() {
    let mut m = manifest_files(&[]);
    compare(&m, true);
    for c in std::iter::once(Component::Core).chain(
        ALLOWED_PARTS
            .iter()
            .map(|p| Component::from_part_name(p).unwrap()),
    ) {
        let name = component_entry(c, &m.target);
        m = manifest_files(&[name, "å/☃", "bin/exact", "😀a"]);
        m.component = c;
        m.files.get_mut(name).unwrap().executable = true;
        for (i, f) in m.files.values_mut().enumerate() {
            f.sha256 = digest(&[i as u8]);
            f.bytes = [0, 9, 10, u64::MAX][i];
        }
        compare(&m, true);
    }
    let controls = (0..=31).map(char::from).collect::<String>();
    let names = [
        "",
        "a",
        "foo",
        "foo/",
        "\u{7f}\u{85}\u{2028}\u{2029}",
        "a/b",
        "λ\tπ\\\"",
        "\r\n🇮🇸",
        &controls,
    ];
    for name in names {
        let mut m = manifest_files(&["bin/exact", "Z", name]);
        m.commit = name.into();
        m.target = name.into();
        for size in [0, 1, 9, 10, 99, 100, 512 * 1024 * 1024, 1 << 63, u64::MAX] {
            m.version = size as u32;
            m.parts.insert(
                "javascript".into(),
                Part {
                    sha256: "a".repeat(64),
                    archive_bytes: size,
                },
            );
            m.parts.insert(
                name.into(),
                Part {
                    sha256: name.into(),
                    archive_bytes: size,
                },
            );
            let x = m.files.get_mut(name).unwrap();
            x.bytes = size;
            x.executable = size % 2 == 1;
            x.sha256 = name.into();
            compare(&m, true);
        }
    }
}
pub fn random(n: u64, s: &str, x: &str, y: &str) {
    let mut m = manifest_files(&[s, x, y]);
    m.version = n as u32;
    m.target = y.into();
    m.commit = x.into();
    if n % 12 != 0 {
        m.component = Component::from_part_name(ALLOWED_PARTS[(n % 12 - 1) as usize]).unwrap();
    }
    let f = m.files.get_mut(s).unwrap();
    f.executable = n & 1 == 1;
    f.bytes = n;
    f.sha256 = y.into();
    if n & 2 != 0 {
        m.parts.insert(
            x.into(),
            Part {
                sha256: s.into(),
                archive_bytes: !n,
            },
        );
    }
    compare(&m, false);
}

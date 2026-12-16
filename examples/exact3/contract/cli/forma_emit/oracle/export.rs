#[test]
fn capture_fe_export() {
    let mut rows = Vec::new();
    for name in [
        "",
        "/",
        ".",
        "./",
        "./app.forma",
        "app.forma",
        "/a",
        "//a",
        "a//b",
        "a/./b",
        "../app.forma",
        "a/./b/./c/",
        "a/b/..",
        "a/../b",
        "雪/♥",
    ] {
        rows.push((
            "baselines",
            name.as_bytes().to_vec(),
            baselines(Path::new(name)).display().to_string(),
        ));
    }
    for digest in ["a", "09aAfF", "0000000000000000"] {
        let mut doc: serde_json::Value =
            serde_json::from_str(&export("forma t\n\ntheme\n  ink = #112233\n").unwrap()).unwrap();
        doc["sets"]["exact"]["sources"][0]["$extensions"]["exact"]["digest"] =
            serde_json::json!(digest);
        let root = std::env::temp_dir().join(format!("capture-keep-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = keep(&root.join("app.forma"), &doc.to_string()).unwrap();
        write_steps(
            &mut rows,
            digest,
            path.file_name().unwrap().to_str().unwrap(),
        );
        rows.push((
            "keep",
            digest.as_bytes().to_vec(),
            path.file_name().unwrap().to_str().unwrap().into(),
        ));
        std::fs::remove_dir_all(root).unwrap();
    }
    let dir = std::env::temp_dir().join(format!("capture-order-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut all = Vec::new();
    for i in [
        12, 3, 19, 0, 17, 5, 11, 18, 2, 16, 7, 14, 1, 15, 9, 4, 13, 6, 10, 8, 20, 21, 22,
    ] {
        let name = match i {
            20 => ".json".into(),
            21 => "a.JSON".into(),
            22 => "ignore".into(),
            _ => format!("{i:02}.json"),
        };
        let path = dir.join(name);
        let file = std::fs::File::create(&path).unwrap();
        file.set_modified(
            std::time::UNIX_EPOCH + std::time::Duration::from_secs(1700000000 + i % 3),
        )
        .unwrap();
        all.push((path, file.metadata().unwrap().modified().unwrap()));
        let order: String = kept_files(&dir)
            .iter()
            .map(|x| (all.iter().position(|p| p == x).unwrap() as u8) as char)
            .collect();
        rows.push(("kept", entries(&all), order));
        for pinned in ["00.json", "02.json", "missing.json"] {
            let mut files = kept_files(&dir);
            let kept = dir.join(pinned);
            files.retain(|(path, _)| *path != kept);
            let removed: String = files
                .drain(KEPT.saturating_sub(1).min(files.len())..)
                .map(|x| (all.iter().position(|p| p == &x).unwrap() as u8) as char)
                .collect();
            rows.push(("fe_evict", eviction_fields(&all, pinned), removed));
        }
    }
    // Pin mtimes so the two valid names also exercise the path tie-break.
    let names = dir.join("stems");
    std::fs::create_dir_all(&names).unwrap();
    let mut stems = Vec::new();
    for name in ["a.json", "ab.json", ".json", "x.JSON"] {
        let path = names.join(name);
        let file = std::fs::File::create(&path).unwrap();
        file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1700000000)).unwrap();
        stems.push((path, file.metadata().unwrap().modified().unwrap()));
        let expected = kept_files(&names).iter()
            .map(|item| (stems.iter().position(|p| p == item).unwrap() as u8) as char)
            .collect::<String>();
        rows.push(("kept", entries(&stems), expected));
    }
    std::fs::remove_dir_all(dir).unwrap();
    crate::fe::save("export.json", rows);
}

fn write_steps(rows: &mut Vec<(&str, Vec<u8>, String)>, digest: &str, kept: &str) {
    for pid in [0, 42, u32::MAX] {
        for phase in 0..=8 {
            let name = if phase < 4 { ".gitignore" } else { kept };
            let tmp = format!(".{name}.{pid}.tmp");
            let (op, a, b) = match phase {
                0 | 4 => (1, &tmp[..], ""),
                1 | 5 => (2, &tmp[..], ""),
                2 => (3, "*\n", ""),
                6 => (4, "", ""),
                3 | 7 => (5, &tmp[..], name),
                _ => (6, name, ""),
            };
            let answer = format!(
                "{}{}{}{a}{b}",
                op as u8 as char,
                crate::fe::width(a.len()),
                crate::fe::width(b.len())
            );
            rows.push((
                "fe_commit",
                crate::fe::packet(pid as usize, phase, &[digest]),
                answer,
            ));
        }
    }
}

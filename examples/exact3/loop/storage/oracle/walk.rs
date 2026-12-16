// DOS, POSIX and non-UTF8 foreign entries must never be opened as targets.
#[test]
fn storage_vectors_walk() {
    use serde_json::json;
    let mut rows = vec![json!(["floor", MIN_FREE_BYTES])];
    for (name, kind, retained, boundary) in [
        ("a".repeat(64), 1, false, false),
        ("0".repeat(64), 1, true, false),
        ("f".repeat(64), 1, false, true),
        ("a".repeat(64), 2, true, false),
        ("a".repeat(64), 3, false, false),
        ("prebuilt-artifacts".into(), 1, false, false),
        ("prebuilt-artifacts".into(), 2, false, false),
        ("A".repeat(64), 1, false, false),
        ("g".repeat(64), 1, false, false),
        ("f".repeat(63), 1, false, false),
        ("0".repeat(65), 1, false, false),
        ("foreign".into(), 2, false, false),
    ] {
        let fixture = tempfile::tempdir().unwrap();
        let root = fixture.path();
        let dir = root.join("target/hourly");
        std::fs::create_dir_all(&dir).unwrap();
        let entry = dir.join(&name);
        match kind {
            1 => std::fs::create_dir(&entry).unwrap(),
            2 => std::os::unix::fs::symlink(root, &entry).unwrap(),
            _ => std::fs::write(&entry, "").unwrap(),
        }
        let mut live = HashSet::new();
        if retained {
            live.insert(name.as_str());
        }
        let descend: Descend = if boundary {
            |_, _| Err(Errno::XDEV)
        } else {
            |fd, n| descent(fd, n)
        };
        let p = prune_with(open(root).unwrap().unwrap(), &live, &[], descend).unwrap();
        rows.push(json!([
            "walk",
            name,
            kind,
            retained,
            boundary,
            p.directories,
            p.left.len(),
            p.partial.len(),
            p.work,
            entry.symlink_metadata().is_ok()
        ]));
    }
    for (blocks, size) in [
        (0u64, 0u64),
        (1, 4096),
        (u64::MAX, 1),
        (u64::MAX, 2),
        (u64::MAX, 0),
        (u64::MAX / 3, 3),
    ] {
        rows.push(json!(["space", blocks, size, blocks.saturating_mul(size)]));
    }
    std::fs::write(
        std::env::var("STORAGE_WALK").unwrap(),
        serde_json::to_vec(&rows).unwrap(),
    )
    .unwrap();
}

// Supplementary fixture for the private entry point. Compiled only
// after the two unmodified Cargo suites, in the disposable workspace.
#[test]
fn storage_audit_settle_without_archive() {
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("entry");
    let target = Target::LinuxX64.tag();
    let mut answers = Vec::new();
    for case in 0..8 {
        fs::create_dir(&entry).unwrap();
        let mut m = Manifest {
            version: 2,
            commit: "a".repeat(40),
            target: target.into(),
            component: Component::Core,
            parts: Default::default(),
            files: Default::default(),
        };
        let payload = b"abcd";
        m.files.insert("bin/exact".into(), File {
            sha256: digest(payload), executable: true, bytes: 4,
        });
        if case == 4 {
            m.version = 1;
        }
        let data = if case == 3 { b"{bad".to_vec() } else { serde_json::to_vec(&m).unwrap() };
        let mut files = Files::new();
        files.insert("manifest.json".into(), (data, false));
        files.insert("bin/exact".into(), (payload.to_vec(), true));
        cache::write_tree(&entry, "pin", 42, files).unwrap();
        match case {
            1 => fs::remove_file(entry.join("manifest.json")).unwrap(),
            2 => fs::write(entry.join("manifest.json"), b"other").unwrap(),
            5 => fs::write(entry.join("bin/exact"), b"abce").unwrap(),
            6 => fs::remove_file(entry.join("bin/exact")).unwrap(),
            _ => {}
        }
        let actual = settle(&entry, "pin", target, case == 7);
        assert_eq!(actual.is_ok(), case == 0, "settle fixture {case}");
        let answer = actual.err().map(|e| {
            (e.code, e.reason.replace(dir.path().to_str().unwrap(), "$TMP"), e.remedy)
        });
        answers.push(answer);
        fs::remove_dir_all(&entry).unwrap();
    }
    fs::write(std::env::var_os("XTC_SETTLE").unwrap(), serde_json::to_vec(&answers).unwrap()).unwrap();
}

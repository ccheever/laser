// The pinned preview cases stop at a missing base line. This forces a
// valid union of two appends with the same measured command identity.
#[cfg(test)]
pub(crate) fn concurrent_control() {
    let repo = tempfile::tempdir().unwrap();
    let root = repo.path();
    let path = RECORD_PATHS.0[0];
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    git(&["init", "-q"]);
    fs::create_dir_all(root.join(path).parent().unwrap()).unwrap();
    fs::write(root.join(".gitattributes"), format!("{path} merge=union\n")).unwrap();
    let record = |s: &str| {
        fs::write(root.join(path), s).unwrap();
        git(&["add", ".gitattributes", path]);
        git(&["write-tree"])
    };
    let a = "{\"command\":\"run\",\"seconds\":1.0,\"build_seconds\":0.0}\n";
    let b = "{\"command\":\"run\",\"seconds\":2.0,\"build_seconds\":0.0}\n";
    let trees = [record(""), record(a), record(b), record(&format!("{a}{b}"))];
    let revisions = trees.each_ref().map(String::as_str);
    let mut expected = Vec::new();
    reference::check_union(root, &[path.into()], revisions, &mut expected).unwrap();
    assert_eq!(expected.len(), 1);
    assert!(expected[0].contains("append one reading"), "{expected:?}");
    let mut actual = Payload::new();
    union(root, &format!("{path}\0"), revisions, &mut actual).unwrap();
    assert_eq!(actual.items(0).collect::<Vec<_>>(), expected);
}

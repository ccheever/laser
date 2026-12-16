// Compare actual filesystem failures and the order of probe and app errors.
fn file_cases() {
    let dir = Path::new(env!("OUT_DIR")).join("admission-files");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("app.contract");
    let mut answers = vec![];
    for (bytes, x) in [
        (None, "true"),
        (Some(&[255][..]), "true"),
        (
            Some(b"component A:\n\xff"),
            "true\n  derive injected = true",
        ),
        (Some(b"\xc0\x80"), "true"),
        (Some(b"\xf0\x9f\x8d"), "true"),
        (Some(b"component ???"), "true\n  derive injected = true"),
        (Some(b"component ???"), "true"),
        (
            Some(b"component A:\n  view:\n    text \"sessionWaitObservation2\""),
            "1 == 2",
        ),
    ] {
        if let Some(data) = bytes {
            std::fs::write(&path, data).unwrap();
        } else if path.exists() {
            std::fs::remove_file(&path).unwrap();
        }
        let error = condition::compile(&dir, x).err().expect("expected refusal");
        answers.push(error.replace(dir.to_str().unwrap(), "<app>"));
    }
    println!("{}", json!(answers));
}

#[test]
fn ao_samples_directory() {
    use exact_store_api::OpenDecision;
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().canonicalize().unwrap().join("support/partition");
    let directory = Directory(NativeDirectory::new(1, Default::default()));
    let mut calls = 0;
    let declined = directory
        .open_next_when(&path, &mut |_| {
            calls += 1;
            OpenDecision::Reject
        })
        .unwrap();
    assert!(declined.is_none() && !path.exists());
    println!("AO directory true false {calls}");
    let (handle, first) = directory.open_next(&path).unwrap();
    directory.close(handle).unwrap();
    println!("AO directory false true {first}");
    calls = 0;
    let (handle, second) = directory
        .open_next_when(&path, &mut |_| {
            calls += 1;
            OpenDecision::Accept
        })
        .unwrap()
        .unwrap();
    assert_eq!(second, first + 1);
    directory.close(handle).unwrap();
    println!("AO directory true true {calls}");
    let existing = directory.open(&path, second).unwrap();
    directory.close(existing).unwrap();
    directory.destroy(&path).unwrap();
}

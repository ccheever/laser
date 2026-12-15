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
    println!("AO store 1 false false 0 4");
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
    let stale = directory.open(&path, first);
    assert!(
        matches!(stale,Err(Refusal::Superseded{requested,recorded}) if requested==first && recorded==second)
    );
    println!("AO store 0 true false 2 5");
    let existing = directory.open(&path, second).unwrap();
    println!("AO store 0 true false 0 3");
    directory.close(existing).unwrap();
    directory.destroy(&path).unwrap();
    println!("AO store 2 false false 0 4");
    let bad = tmp.path().join("invalid.stage/nested/Origin");
    let denied = directory.open_next(&bad);
    assert!(
        matches!(denied,Err(Refusal::CannotRecover(ref reason)) if reason.contains("name ends in .stage"))
    );
    println!("AO store 0 false false 2 5");
    calls = 0;
    let denied = directory.open_next_when(&bad, &mut |_| {
        calls += 1;
        OpenDecision::Accept
    });
    assert_eq!(calls, 1);
    assert!(matches!(denied, Err(Refusal::CannotRecover(_))));
    println!("AO store 0 false true 2 5");
}

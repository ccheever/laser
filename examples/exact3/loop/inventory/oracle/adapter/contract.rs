#[test]
fn inventory_contract() {
    assert_eq!(tree::digest([]),"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    let stats=work::Work::default();
    stats.add(|c|c.bytes_hashed+=22);
    assert_eq!(stats.counts().bytes_hashed,22);
    assert!(under("x/a","x"));
    validate_path("x").unwrap();
    assert!(lockfiles::input("p/Cargo.lock"));
    let repo=crate::tests::Repo::new();
    let root=repo.directory.path();
    let lock=fs::read_to_string(root.join("Cargo.lock")).unwrap();
    assert!(lock::projection(&lock,&["app"].into()).unwrap().contains("leaf"));
    let work=std::rc::Rc::new(work::Work::default());
    let id=gate::tree_id(root,None).unwrap().0;
    let inputs=tree::inventory_with(root,&id,None,work.clone()).unwrap();
    let file=&inputs["leaf/src/lib.rs"];
    assert_eq!(file.bytes().unwrap(),fs::read(root.join("leaf/src/lib.rs")).unwrap());
    assert_eq!(tree::content_key(&inputs,&["missing".into()].into(),"i").len(),64);
    assert_eq!(tree::stat_changes(root,"x",Default::default()).unwrap_err(),"invalid index stat entry");
    let tmp=tempfile::tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("obsolete/sub")).unwrap();
    fs::write(tmp.path().join("obsolete/sub/foo"),b"old").unwrap();
    tree::sync_snapshot(&inputs,tmp.path()).unwrap();
    assert!(!tmp.path().join("obsolete").exists());
    tree::sync_snapshot(&inputs,tmp.path()).unwrap();
    assert!(lockfiles::check(root).unwrap()["passed"].as_bool().unwrap());
    assert!(validate_path("../bad").unwrap_err().starts_with("path \"../bad\" "));
    let path=tmp.path().join("entry");
    assert_eq!(read_json::<u32>(&path).unwrap(),None);
    write_json(&path,&7u32).unwrap();
    assert_eq!(read_json::<u32>(&path).unwrap(),Some(7));
    assert!(read_json::<String>(&path).unwrap_err().ends_with("remove the corrupt cache entry and retry"));
    let bad=tmp.path().join("bad");
    fs::create_dir(&bad).unwrap();
    assert!(write_json(&bad,&7u32).is_err());
    assert_eq!(fs::read_dir(tmp.path()).unwrap().filter_map(Result::ok).filter(|x|x.file_name().as_encoded_bytes().starts_with(b".tmp")).count(),0);
    assert!(inventory::lo_inventory_tracked(b"dir/x",b"dir").unwrap());
}

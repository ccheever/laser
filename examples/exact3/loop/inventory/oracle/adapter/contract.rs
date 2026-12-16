#[test]
fn inventory_contract() {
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
    tree::sync_snapshot(&inputs,tmp.path()).unwrap();
    assert!(lockfiles::check(root).unwrap()["passed"].as_bool().unwrap());
    assert!(inventory::lo_inventory_tracked(b"dir/x",b"dir").unwrap());
}

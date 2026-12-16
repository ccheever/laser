#[test]
fn storage_load_contract() {
    let root = tempfile::tempdir().unwrap();
    let dir = "loop/tables/units";
    let name = "loop/tables/units/example.toml";
    std::fs::create_dir_all(root.path().join(dir)).unwrap();
    std::fs::write(root.path().join(name), "").unwrap();
    let paths = BTreeSet::from([name.to_owned(), "unrelated".to_owned()]);
    assert_eq!(
        lo_load_toml_files(root.path(), dir, &paths),
        lo_stock_toml_files(root.path(), dir, &paths)
    );
    for path in [name, "loop/tables/units/all.toml"] {
        assert_eq!(lo_load_unit_id(path), lo_stock_unit_id(path));
    }
}

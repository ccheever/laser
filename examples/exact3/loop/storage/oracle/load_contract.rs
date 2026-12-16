#[test]
fn storage_load_contract() {
    let root = tempfile::tempdir().unwrap();
    let dir = "loop/tables/units";
    let name = "loop/tables/units/example.toml";
    std::fs::create_dir_all(root.path().join(dir)).unwrap();
    std::fs::write(root.path().join(name), "").unwrap();
    let paths = BTreeSet::from([name.to_owned(), "unrelated".to_owned()]);
    let stock = std::env::var("LO_STORAGE_ANSWER");
    let list = if stock.as_deref() == Ok("paths") {
        lo_stock_toml_files
    } else {
        lo_load_toml_files
    };
    let unit = if stock.as_deref() == Ok("unit_id") {
        lo_stock_unit_id
    } else {
        lo_load_unit_id
    };
    assert_eq!(
        list(root.path(), dir, &paths),
        lo_stock_toml_files(root.path(), dir, &paths)
    );
    for path in [name, "loop/tables/units/all.toml"] {
        assert_eq!(unit(path), lo_stock_unit_id(path));
    }
    lo_port::check_visits();
}

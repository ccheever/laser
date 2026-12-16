// The guide examples use mapped=false. Exercise the mapped branches and
// early read failure in a separate target alongside the original tests.
#[test]
fn mapped_paths() {
    let directory = std::env::temp_dir().join(format!("vocab-map-{}", std::process::id()));
    std::fs::create_dir(&directory).unwrap();
    let path = directory.join("App.contract");
    assert!(contract::compile_path_all(&path, true).is_err());
    let source = "component App\n  view\n    text \"ok\"\n";
    std::fs::write(&path, source).unwrap();
    assert!(contract::compile_path_all(&path, true).unwrap().1.is_some());
    assert!(contract::compile_path_source_all(&path, source, true)
        .unwrap()
        .1
        .is_some());
    assert!(contract::compile_path_all_warned(&path, true)
        .0
        .unwrap()
        .1
        .is_some());
    let invalid = "component App\n  view\n    text \"unfinished\n";
    std::fs::write(&path, invalid).unwrap();
    assert!(contract::compile_path_source_all(&path, invalid, false).is_err());
    assert!(contract::compile_path_all_warned(&path, false).0.is_err());
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(directory).unwrap();
}

// The source-contract case uses std::fs itself. Read its exact inputs
// through the library too, and mirror them for a second unchanged run.
use std::cell::Cell;
use std::path::Path;
pub fn cases(source: &str) {
    let contract = source
        .split_once("fn windows_fs_sources_keep_cross_platform_contract()")
        .unwrap()
        .1;
    let names: Vec<_> = contract
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|s| s.starts_with("src/") || *s == "Cargo.toml")
        .collect();
    assert_eq!(names.len(), 10);
    for (i, name) in names.into_iter().enumerate() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        let expected = std::fs::read(&path).unwrap();
        let size = expected.len();
        let polls = Cell::new(0);
        let actual =
            exact_fs::read_bounded_file(std::fs::File::open(&path).unwrap(), size as u64, &|| {
                polls.set(polls.get() + 1);
                false
            })
            .unwrap();
        assert_eq!(actual, expected);
        #[cfg(adapter)]
        {
            let root = std::env::var_os("FIXTURE_ROOT").unwrap();
            let copy = Path::new(&root).join(name);
            std::fs::write(&copy, &actual).unwrap();
        }
        println!("pub fn test_efs_fixture_{i}() -> bool:\n\tfacets no_gc, fuel\n\t// {name}\n\treturn efs_read_case(size: {size},cap: {size},cancel: 0,calls: {},code: 0,progress: {size})",polls.get());
    }
}

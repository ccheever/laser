use std::{fs, path::PathBuf};
type Result<T> = std::result::Result<T, String>;
mod seed_patches;
use seed_patches::*;

fn main() {
    let head = fs::read_to_string(PathBuf::from(env!("RUST_TREE")).join("apple/swift/Head.swift"))
        .unwrap();
    let reg = registry();
    assert_eq!(reg.schema_version, 1);
    let names = ["é", "aa", "ab", "", "é", "aaa", "a", "a"];
    assert!(seed_patches::names::paged(Some("é"), names.len(), |i| names[i], 1).0);
    assert_eq!(
        seed_patches::names::paged(None, names.len(), |i| names[i], 1).1,
        names.into_iter().collect()
    );
    assert!(!seed_patches::wide::valid(b"abc\xff", 4));
    assert!(seed_patches::wide::valid("abc🧩".as_bytes(), 4));
    assert_eq!(
        seed_patches::wide::apply(&reg, "Head.swift", head.as_bytes(), SeedSelection::All, 11)
            .unwrap(),
        reg.apply_to_source("Head.swift", &head, SeedSelection::All)
            .unwrap()
    );
    assert!(reg.contains_seed("head-drops-title"));
    assert!(reg.files().contains("Head.swift"));
    let patched = reg
        .apply_to_source("Head.swift", &head, SeedSelection::Only("head-drops-title"))
        .unwrap();
    assert!(patched.contains("head-drops-title"));
    let all = apply_to_source("Head.swift", &head, SeedSelection::All).unwrap();
    assert!(all.contains("head-drops-title"));
    let mut bytes = String::new();
    emit_release_session_stubs(&mut bytes, true);
    assert!(bytes.contains("seedOverride"));
    bytes.clear();
    emit_release_image_stub(&mut bytes, true);
    assert!(bytes.contains("configure(source:"));
    let source = PathBuf::from("apple/swift/Head.swift");
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::write(&source, &head).unwrap();
    let target = PathBuf::from("target");
    let expected = target.join("Head.swift");
    assert_eq!(
        stage_file(&source, &target, SeedSelection::All).unwrap(),
        expected
    );
    let mut paths = [source.clone()];
    stage_sources(&mut paths, &target, SeedSelection::All).unwrap();
    assert_eq!(paths[0], expected);
    paths[0] = source.clone();
    stage_development_sources(true, &mut paths, &target).unwrap();
    assert_eq!(paths[0], target.join("seeded_swift/Head.swift"));
    assert_eq!(fs::read_to_string(&paths[0]).unwrap(), all);
    fs::write(&source, [0xff]).unwrap();
    let invalid = fs::read_to_string(&source).unwrap_err().to_string();
    assert_eq!(
        stage_file(&source, &target, SeedSelection::All).unwrap_err(),
        invalid
    );
}

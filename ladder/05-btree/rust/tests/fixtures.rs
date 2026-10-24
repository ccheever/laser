use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn run(script: &Path) -> Vec<u8> {
    let out = Command::new(env!("CARGO_BIN_EXE_kvstore")).arg(script).output().unwrap();
    assert!(out.status.success(), "{} exited {:?}", script.display(), out.status);
    out.stdout
}

#[test]
fn public_fixtures() {
    let dir = root().join("fixtures/public");
    let mut scripts: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "ops"))
        .collect();
    scripts.sort();
    assert!(!scripts.is_empty());
    let failed: Vec<String> = scripts
        .iter()
        .filter(|s| run(s) != fs::read(s.with_extension("out")).unwrap())
        .map(|s| s.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert!(failed.is_empty(), "failed fixtures: {failed:?}");
}

#[test]
fn env_input_is_accepted() {
    let script = root().join("fixtures/public/01-basics.ops");
    let out = Command::new(env!("CARGO_BIN_EXE_kvstore")).env("KV_INPUT", &script).output().unwrap();
    assert_eq!(out.stdout, fs::read(script.with_extension("out")).unwrap());
}

#[test]
fn benchmark_matches_golden() {
    let bench = root().join("bench/input.ops");
    if !bench.exists() {
        return;
    }
    assert!(run(&bench) == fs::read(root().join("bench/golden.out")).unwrap(), "benchmark output differs");
}

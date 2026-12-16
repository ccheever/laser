// Compiled as a private child of artifacts in a disposable copy of exact-loop.
use super::*;
use std::io::Write;

#[test]
fn artifact_vectors() {
    let mut output = std::fs::File::create(std::env::var_os("ART_VECTORS").unwrap()).unwrap();
    let mut logs: Vec<String> = include_str!("artifacts/evidence_tests.rs")
        .lines()
        .filter_map(|s| s.split_once("running "))
        .filter_map(|(_,tail)| tail.split_once("\\n"))
        .map(|(s,_)| format!("running {}", s.replace("{}", "2")))
        .collect();
    logs.extend(["", "running 0 tests", "running 1 test\r\nrunning 35 tests\n",
        "running +7 tests\u{2002}", "running 1  test", "running -1 test", "running 01 test\t",
        "running 4 tests!"," running 4 tests", "running 18446744073709551615 tests",
        "running 18446744073709551616 tests", "running 0 tests\nrunning 9 tests",
        "running  tests", "running + test", "running 4 tests\nxxx\nrunning 2 test"]
        .map(String::from));
    let mut seed = 76531u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        logs.push(format!("running {} tests\n",seed));
    }
    for log in logs {
        writeln!(output,"{}",serde_json::json!(["count",log,libtest_count(&log)])).unwrap();
    }
    for path in ["", "Cargo.toml", "./Cargo.toml", "/Cargo.toml", "xCargo.toml", "Cargo.toml/.",
                 "abc/Cargo.toml/", "a/../Cargo.toml", "a/b/../../../../Cargo.toml", "a/Cargo.lock",
                 "../Cargo.toml", "a//./b/../c/Cargo.toml", "☃/Cargo.toml", "side/member/Cargo.toml",
                 "other/member/Cargo.toml", "side/Cargo.toml", "other/Cargo.toml", "a/./../Cargo.toml/",
                 "a/Cargo.toml/..", "foo/../b/c/../Cargo.toml", "side", "other"] {
        writeln!(output,"{}",serde_json::json!(["relative",path,relative_manifest(path)])).unwrap();
        writeln!(output,"{}",serde_json::json!(["directory",path,workspace_directory(Path::new(path))])).unwrap();
    }
}

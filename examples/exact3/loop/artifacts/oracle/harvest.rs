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
    let mut commands = vec![
        "", "env", "env X=1 cargo test", "X='a b' sh -c 'Y=c cargo test first&&bun test x'",
        "cd a ; bun test b | c || d", "env a=1 sh -c \"sh -c 'echo hi'\"",
        "sh -c 'a&&b' && sh -c 'c && d'", "x # end\n\\x a\\ b", "a\\", "a \"\\a\\$\"",
        "a 'b", "a \"b", "sh -c \"'\"", "env 0=bad =bad _=ok", "a &&", "|| x",
        "a '' b", "x \"\" a\\\nb", "env Y=2 bun test 'one two' && bun test two",
        "sh -c 'env Z=3 bun test abc && bun test def'", "a '&&' b", "sh -c ''",
        "cargo test --lib -p foo", "cargo test --manifest-path=side/Cargo.toml --lib",
        "env Z=9 A=2 Z=1 cargo run --bin example -- aa", "cargo test foo bar",
        "cargo test --manifest-path side/Cargo.toml -Fabc", "cargo build --offline",
    ].into_iter().map(str::to_string).collect::<Vec<_>>();
    for line in include_str!("artifacts/evidence_tests.rs").lines() {
        if let Some(s) = line.split('"').nth(1) {
            if (s.contains("cargo ") || s.contains("bun test ")) && !s.contains('{') && !s.contains('\\') {
                commands.push(s.into());
            }
        }
    }
    commands.extend(["bun test 'a b' && bun test ''", "cd a && bun test && bun test", "bun test || bun test", "bun test && bun test &&", "foo bun test && env A='a b' bun test a", "bun test \"a'b\" && bun test 'a^b!'"].map(String::from));
    for cmd in commands {
        if cmd.contains("bun") {
            writeln!(output,"{}",serde_json::json!(["chain",cmd,chained_bun_steps(&cmd)])).unwrap();
        }
        let split=steps(&cmd).map(|v| v.into_iter().map(|s| (s.joined,s.assignments,s.words)).collect::<Vec<_>>());
        writeln!(output,"{}",serde_json::json!(["steps",cmd,split])).unwrap();
    }
}

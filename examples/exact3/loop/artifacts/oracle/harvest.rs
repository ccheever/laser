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
    let shell_len=commands.len();
    commands.extend(["cargo test --offline --manifest-path side/Cargo.toml -p member --lib first -- --exact",
        "cargo test --manifest-path=side/Cargo.toml -- --help", "cargo test --manifest-path=side/Cargo.toml --doc",
        "cargo test --manifest-path", "cargo test --manifest-path=-p","cargo test --manifest-path=",
        "cargo test --manifest-path x --manifest-path y","cargo test --manifest-path 'a*'","cargo build --config=x",
        "cargo test --target-dir t","cargo test --help","cargo test --list","cargo test -- --list","cargo test --no-run",
        "cargo test -p --features --test=foo", "cargo clippy -p abc -- -D warnings", "cargo test --doc x -- --skip y",
        "cargo test --tests selected","cargo test --bin tool -- --exact selected",
        "env =123 cargo test", "a-b=2 cargo build","CARGO=x cargo build", "PATH=x cargo run", "cargo test --features a",
        "cargo test --lib -- 'a b'", "cargo test -- A", "x='\"é' a=3 cargo test foo", "cargo run foo","echo cargo test",
        "cargo test --target-dir=t","cargo test --manifest-path=x #ok", "cargo test 'a$b'"].map(String::from));
    for word in ["-p", "--package","--package=", "--package=abc","-p=","-px","-p=x","p","--pack","--test","--test=one","--tests"] {
        for (flag,short) in [("--package","-p"),("--test","--test")] {
            let selected=option_values(&[word,"NEXT"],flag,short);
            writeln!(output,"{}",serde_json::json!(["option",word,[flag,short,selected.first()]])).unwrap();
        }
    }
    for cmd in &commands {
        let parsed=parse(cmd).map(|c| serde_json::json!([c.words,c.args,c.env,c.manifest,c.build_only,c.run,c.workspace_test(),has_target_selector(&c.words),c.words.iter().any(|w|w=="--doc")]));
        writeln!(output,"{}",serde_json::json!(["parse",cmd,parsed])).unwrap();
        if parsed.is_some() {
            let ws=if cmd.contains("manifest-path") {Some(Path::new("side"))} else {None};
            writeln!(output,"{}",serde_json::json!(["key",cmd,[ws,Plan::key(cmd,ws)]])).unwrap();
        }
    }
    for i in 0..48 {
        let mut unit: crate::units::Unit=toml::from_str("check = 'cargo test --lib'\ngate = true\n").unwrap();
        if i&1!=0 {unit.builds=Some(if i%5==0 {" "} else {"compiler"}.into())}
        if i&2!=0 {unit.exclusive.push("build-directory".into())}
        if i&4!=0 {unit.prepare=Some("cargo build".into())}
        if i&8!=0 {unit.check="cargo build".into()}
        if i&16!=0 {unit.workspaces.mismatched=true}
        if i&32!=0 {unit.warm=true}
        let flags=[unit.warm,unit.builds.is_some(),unit.builds.as_ref().is_some_and(|r|r.trim().is_empty()),!unit.exclusive.is_empty(),check_key(&unit).is_some(),unit.prepare.is_some(),false,false,i&8!=0,false,unit.workspaces.mismatched,i&2!=0,i&4!=0];
        let answer=u32::from(undeclared(&unit))+2*u32::from(shared_writer(&unit))+4*u32::from(guard_declared(&unit));
        writeln!(output,"{}",serde_json::json!(["policy",flags,answer])).unwrap();
    }
    commands.truncate(shell_len);
    for cmd in commands {
        if cmd.contains("bun") {
            writeln!(output,"{}",serde_json::json!(["chain",cmd,chained_bun_steps(&cmd)])).unwrap();
        }
        let split=steps(&cmd).map(|v| v.into_iter().map(|s| (s.joined,s.assignments,s.words)).collect::<Vec<_>>());
        writeln!(output,"{}",serde_json::json!(["steps",cmd,split])).unwrap();
    }
}

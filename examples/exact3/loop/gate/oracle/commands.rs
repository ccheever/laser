#[test]
fn lo_gate_commands() {
    let day = include_str!("tests/day_two.rs");
    let mut inputs = BTreeSet::new();
    for marker in ["fn prepare_command_classification()", "fn build_derivation_refuses_shell_programs"] {
        let function = day.split_once(marker).unwrap().1.split_once("\n}").unwrap().0;
        let quoted = regex::Regex::new(r#""(?:[^"\\]|\\.)*""#).unwrap();
        for literal in quoted.find_iter(function) {
            let value: String = serde_json::from_str(literal.as_str()).unwrap();
            inputs.insert(value.clone());
            inputs.extend(value.split(" && ").map(str::to_owned));
        }
    }
    for extra in ["cargo build 'a\\\"b'", "", "cargo", "cargo test", "cargo build", " cargo\tbuild  x  ",
        "cargo\t test\t--doc --doc x --", "cargo test -- --list", "cargo test --docX",
        "cargo test --no-run --", "cargo test --doc && cargo build -p y && cargo test",
        "cargo test && ", " && cargo test", "cargo build --help", "cargo test --list",
        "cargo test -p a-b/c_d.e:F=0,9+Z", "cargo build #", "cargo build ;", "cargo build &",
        "cargo build |", "cargo build ||", "cargo build \\", "cargo build '", "cargo build \"",
        "env FOO_BAR_LONG=1 cargo build", "env =x=y cargo build", "env A== cargo build",
        "env cargo build", "env env B=0 cargo test --no-run", "env '' cargo build",
        "cargo 't'es\"t\" --no\\-run", "cargo test '--no-run' --", "cargo test --no-runX",
        "cargo test # --no-run", "# hello\ncargo build", "cargo bu\\\nild",
        "cargo test \"--no\\-run\"", "cargo build '||'", "cargo test --no-run | x",
        "cargo build x#y", "cargo build\r", "cargo test --no-run δ", "cargo build \0",
        "cargo test --no-run '\\''", "cargo test --no-run\n# tail", "cargo test --no-run -- --help",
        "cargo test --no-run && true", "env A=1\tB=2 cargo test --no-run"] {
        inputs.insert(extra.to_owned());
    }
    let mut rows = Vec::new();
    for check in inputs {
        let mut unit = Unit::default();
        unit.check = check;
        let plain = text(&unit);
        unit.prepare = Some("prep λ".into());
        rows.push(serde_json::json!([unit.check, build_command(&unit.check),
            prepare_part_only_builds(&unit.check),plain,text(&unit)]));
    }
    fs::write(std::env::var("LO_GATE_COMMANDS").unwrap(),serde_json::to_string_pretty(&rows).unwrap()+"\n").unwrap();
}

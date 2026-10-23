use super::*;
use laser_core::{FileId, diag::Diagnostics};

fn checked(sources: &[String]) -> (Vec<File>, Tables) {
    let mut diags = Diagnostics::new();
    let mut files = vec![];
    let mut next = 0;
    for (i, text) in sources.iter().enumerate() {
        let (file, id) = laser_syntax::parse_file(FileId(i as u32), text, next, &mut diags);
        next = id;
        files.push(file);
    }
    let tables = laser_sema::check_package(&files, &mut diags);
    assert!(!diags.has_errors(), "{:?}", diags.items);
    (files, tables)
}

fn example(name: &str) -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name);
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "lsr"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect()
}

fn scratch(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("laser-native-{label}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn outcomes(sources: &[String], emitter: Emitter, label: &str) -> Vec<(String, String)> {
    let (files, tables) = checked(sources);
    let built = match build(&files, &tables, emitter, Mode::Tests, &scratch(label)) {
        Ok(b) => b,
        Err(BuildError::Unsupported(u)) => panic!("unsupported: {u:?}"),
        Err(BuildError::Toolchain(t)) => panic!("{t}"),
    };
    (0..built.tests.len())
        .map(|i| {
            let o = run_test(&built.binary, i);
            (built.tests[i].clone(), format!("{} {:?}", o.status, o.code))
        })
        .collect()
}

#[test]
fn key_encoder_tests_pass_natively_through_rust() {
    for (name, outcome) in outcomes(&example("key_encoder"), Emitter::Rust, "ke-rust") {
        assert_eq!(outcome, "passed None", "{name}");
    }
}

#[test]
fn key_encoder_tests_pass_natively_through_c() {
    for (name, outcome) in outcomes(&example("key_encoder"), Emitter::C, "ke-c") {
        assert_eq!(outcome, "passed None", "{name}");
    }
}

const FAULTS: &str = r#"
fn add(a: i53, b: i53) -> i53 { a + b }
fn second(xs: []u8) -> u8 { xs[1] }
test "passes" { assert add(1, 2) == 3 }
test "fails" { assert add(1, 2) == 4 }
test "i53 overflow" { let big: i53 = 9007199254740991
    assert add(big, 1) > 0 }
test "index" { let xs: List<u8> = [1]
    assert second(xs) == 0 }
test "u8 overflow" { let a: u8 = 200
    assert a + a > 0 }
test "divide" { let z: i64 = 0
    assert 1 / z == 0 }
test "shift" { let n: i64 = 1
    let s: i64 = 64
    assert n << s == 0 }
"#;

// Failures and traps must report the codes Pilot reports.
#[test]
fn faults_report_pilot_codes_under_both_emitters() {
    let expected = [
        ("passes", "passed None"),
        ("fails", "failed Some(\"E_ASSERT_FAILED\")"),
        ("i53 overflow", "trap Some(\"E_OVERFLOW\")"),
        ("index", "trap Some(\"E_INDEX_OUT_OF_RANGE\")"),
        ("u8 overflow", "trap Some(\"E_OVERFLOW\")"),
        ("divide", "trap Some(\"E_DIVIDE_BY_ZERO\")"),
        ("shift", "trap Some(\"E_OVERFLOW\")"),
    ];
    for emitter in [Emitter::C, Emitter::Rust] {
        let got = outcomes(
            &[FAULTS.to_string()],
            emitter,
            &format!("faults-{}", emitter.name()),
        );
        let got: Vec<_> = got.iter().map(|(n, o)| (n.as_str(), o.as_str())).collect();
        assert_eq!(got, expected, "{}", emitter.name());
    }
}

//! @ref LLP 0007#build-7-author-frictions--2026-10-24 — P66 argv after -- is application data
use super::*;
use std::{io::Cursor, path::Path, process::Command};

struct MainCase {
    args: Vec<std::ffi::OsString>,
    stdout: String,
    trap: Option<&'static str>,
}

fn assert_main_fixture(name: &str, cases: &[MainCase]) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let path = root.join(format!("tests/native/{name}.lsr"));
    for ghost in [false, true] {
        for case in cases {
            let mut args = vec!["run".into(), path.as_os_str().to_owned()];
            if ghost {
                args.push("--ghost".into());
            }
            args.push("--".into());
            args.extend(case.args.iter().cloned());
            let (mut stdout, mut stderr) = (vec![], vec![]);
            let status = run_with_os_terminal_io(
                &args,
                &mut Cursor::new([]),
                &mut stdout,
                &mut stderr,
                false,
            );
            assert_eq!(
                status,
                if case.trap.is_some() { 101 } else { 0 },
                "{}",
                String::from_utf8_lossy(&stderr)
            );
            assert_eq!(stdout, case.stdout.as_bytes());
            if let Some(code) = case.trap {
                assert!(String::from_utf8_lossy(&stderr).contains(code));
                assert!(!String::from_utf8_lossy(&stderr).contains("panicked"));
            }
        }
    }
    let c = commands::Compilation::load(&[path.to_string_lossy().into_owned()], true).unwrap();
    assert_eq!(c.errors(), 0, "{:?}", c.check_diags.items);
    let reports = test_support::reports(&c, None, None);
    assert!(reports.iter().all(|r| r.status == "passed"), "{reports:?}");
    for emitter in [laser_native::Emitter::C, laser_native::Emitter::Rust] {
        let dir = root.join(format!(
            "target/build7-{name}-{}-{}",
            emitter.name(),
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let built = match laser_native::build(
            &c.files,
            c.tables.as_ref().unwrap(),
            emitter,
            laser_native::Mode::Main,
            &dir,
        ) {
            Ok(b) => b,
            Err(laser_native::BuildError::Unsupported(u)) => panic!("{u:?}"),
            Err(laser_native::BuildError::Toolchain(t)) => panic!("{t}"),
        };
        let mut binaries = vec![built.binary];
        if emitter == laser_native::Emitter::C {
            for sanitizer in ["address", "undefined"] {
                let binary = dir.join(sanitizer);
                let output = Command::new("cc")
                    .args([
                        "-std=c11",
                        "-O1",
                        "-g",
                        "-w",
                        &format!("-fsanitize={sanitizer}"),
                        "-fno-sanitize-recover=all",
                    ])
                    .arg(&built.source)
                    .arg("-lm")
                    .arg("-o")
                    .arg(&binary)
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                binaries.push(binary);
            }
        }
        for binary in binaries {
            for case in cases {
                let output = Command::new(&binary).args(&case.args).output().unwrap();
                assert_eq!(
                    output.status.code(),
                    Some(if case.trap.is_some() { 101 } else { 0 }),
                    "{}: {}",
                    binary.display(),
                    String::from_utf8_lossy(&output.stderr)
                );
                assert_eq!(output.stdout, case.stdout.as_bytes());
                if let Some(code) = case.trap {
                    assert!(String::from_utf8_lossy(&output.stderr).contains(code));
                }
                assert!(!String::from_utf8_lossy(&output.stderr).contains("Sanitizer"));
            }
        }
    }
}

#[test]
fn pilot_and_both_native_mains_observe_exact_program_arguments() {
    let program_args = [
        "",
        "hé",
        "--ghost",
        "--json",
        "--human",
        "--records",
        "--help",
        "--",
        "a b",
    ];
    let mut cases = vec![
        MainCase {
            args: program_args.map(Into::into).to_vec(),
            stdout: format!("{}:{}", program_args.len(), program_args.join("|")),
            trap: None,
        },
        MainCase {
            args: vec![],
            stdout: "0:".into(),
            trap: None,
        },
    ];
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        for bytes in [vec![255], vec![0xc3]] {
            cases.push(MainCase {
                args: vec![std::ffi::OsString::from_vec(bytes)],
                stdout: "".into(),
                trap: Some("E_CONVERSION_FAILED"),
            });
        }
    }
    assert_main_fixture("arguments", &cases);
}

#[test]
fn caps_and_args_survive_every_value_container() {
    assert_main_fixture(
        "argument_containers",
        &[
            MainCase {
                args: vec!["one".into(), "hé".into()],
                stdout: "20".into(),
                trap: None,
            },
            MainCase {
                args: vec![],
                stdout: "0".into(),
                trap: None,
            },
        ],
    );
}

#[test]
#[cfg(unix)]
fn unread_non_utf8_arguments_do_not_trap() {
    use std::os::unix::ffi::OsStringExt;
    assert_main_fixture(
        "arguments_unused",
        &[MainCase {
            args: vec![std::ffi::OsString::from_vec(vec![255])],
            stdout: "ok".into(),
            trap: None,
        }],
    );
}

#[test]
fn args_authority_cannot_be_forged_or_used_without_its_effects() {
    use std::collections::BTreeMap;
    for (source, code) in [
        ("fn forged() -> Args { Args {} }", "E_FORGED_CAPABILITY"),
        (
            "fn read(args: Args) -> size ! {alloc, io} { args.list().len() }",
            "E_EFFECT_NOT_DECLARED",
        ),
        (
            "fn read(args: Args) -> List<string> ! {alloc} { args.list() }",
            "E_EFFECT_NOT_DECLARED",
        ),
    ] {
        let inputs = session_compile::inputs(BTreeMap::from([("args.lsr".into(), source.into())]));
        let c = commands::Compilation::from_inputs(inputs, true).unwrap();
        assert!(
            c.check_diags.items.iter().any(|d| d.code == code),
            "{:?}",
            c.check_diags.items
        );
    }
}

#[test]
fn argument_fake_setter_rejects_host_authority() {
    use std::collections::BTreeMap;
    let source = "fn main(caps: Caps) ! {alloc, io} { caps.args.set_for_test([\"forged\"]) }";
    let inputs = session_compile::inputs(BTreeMap::from([("args.lsr".into(), source.into())]));
    let c = commands::Compilation::from_inputs(inputs, true).unwrap();
    assert_eq!(c.errors(), 0, "{:?}", c.check_diags.items);
    let mut diags = laser_core::diag::Diagnostics::new();
    let report = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
    assert_eq!(report.status, "trap");
    assert!(diags.items.iter().any(|d| d.code == "E_FORGED_CAPABILITY"));
}

#[test]
fn retained_pilot_session_supplies_argument_authority() {
    use laser_core::Json;
    let mut session = crate::session::Protocol::new();
    let loaded = session.handle_line(
        r#"{"id":1,"op":"load","files":[{"path":"main.lsr","text":"fn main(caps: Caps) {}"}]}"#,
    );
    assert_eq!(loaded.get("ok"), Some(&Json::Bool(true)), "{loaded:?}");
    for (expr, expected) in [
        ("caps.args.list().len()", Json::from(0i64)),
        (
            "caps.args.set_for_test([\"session\", \"args\"])",
            Json::Null,
        ),
        ("caps.args.list().join(\"|\")", Json::from("session|args")),
    ] {
        let mut request = Json::object();
        request.set("id", 2i64);
        request.set("op", "eval");
        request.set("as", "result");
        request.set("expr", expr);
        let result = session.handle_line(&request.to_string_compact());
        assert_eq!(result.get("ok"), Some(&Json::Bool(true)), "{result:?}");
        assert_eq!(result.get("value"), Some(&expected), "{result:?}");
    }
}

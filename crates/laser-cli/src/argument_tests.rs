//! @ref LLP 0007#build-7-author-frictions--2026-10-24 — P66 argv after -- is application data
use super::*;
use std::{io::Cursor, path::Path, process::Command};

#[test]
fn pilot_and_both_native_mains_observe_exact_program_arguments() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let path = root.join("tests/native/arguments.lsr");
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
    let expected = format!("{}:{}", program_args.len(), program_args.join("|"));
    for ghost in [false, true] {
        let mut args = vec!["run".to_string(), path.to_string_lossy().into_owned()];
        if ghost {
            args.push("--ghost".into());
        }
        args.push("--".into());
        args.extend(program_args.map(str::to_owned));
        let (mut stdout, mut stderr) = (vec![], vec![]);
        assert_eq!(
            run_with_io(&args, &mut Cursor::new([]), &mut stdout, &mut stderr),
            0,
            "{}",
            String::from_utf8_lossy(&stderr)
        );
        assert_eq!(stdout, expected.as_bytes());
    }
    let c = commands::Compilation::load(&[path.to_string_lossy().into_owned()], true).unwrap();
    assert_eq!(c.errors(), 0, "{:?}", c.check_diags.items);
    let reports = test_support::reports(&c, None, None);
    assert_eq!(reports.len(), 2);
    assert!(reports.iter().all(|r| r.status == "passed"), "{reports:?}");
    for emitter in [laser_native::Emitter::C, laser_native::Emitter::Rust] {
        let dir = root.join(format!(
            "target/build7-args-{}-{}",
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
        for (args, expected) in [(&program_args[..], expected.as_str()), (&[][..], "0:")] {
            let output = Command::new(&built.binary).args(args).output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(output.stdout, expected.as_bytes());
        }
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStringExt;
            let output = Command::new(&built.binary)
                .arg(std::ffi::OsString::from_vec(vec![255]))
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(101));
            assert!(String::from_utf8_lossy(&output.stderr).contains("E_CONVERSION_FAILED"));
        }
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
                let output = Command::new(binary).args(program_args).output().unwrap();
                assert!(
                    output.status.success(),
                    "{}",
                    String::from_utf8_lossy(&output.stderr)
                );
                assert_eq!(output.stdout, expected.as_bytes());
            }
        }
    }
}

#[test]
fn args_authority_cannot_be_forged_or_used_without_io() {
    use std::collections::BTreeMap;
    for (source, code) in [
        ("fn forged() -> Args { Args {} }", "E_FORGED_CAPABILITY"),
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

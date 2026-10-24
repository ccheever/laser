//! `laser build --target native` and `laser test --target native`: the
//! checked package through laser-native's emitters and the system compiler.
//! Pilot remains the reference; these commands report the same test records
//! so the two can be compared run for run.
//! @ref LLP 0001.018#2-decisions-this-specification-fixes — decision 37

use crate::{
    commands::Compilation,
    output::{Output, record},
};
use laser_core::{Diagnostic, Json};
use laser_native::{BuildError, Built, Emitter, Mode};
use std::{path::Path, time::Instant};

pub(crate) fn emitter(name: &str) -> Result<Emitter, String> {
    match name {
        "c" => Ok(Emitter::C),
        "rust" => Ok(Emitter::Rust),
        other => Err(format!("unknown emitter `{other}`; use c or rust")),
    }
}

fn load(path: &str) -> Result<Compilation, String> {
    let root = Path::new(path);
    let paths = if root.is_dir() && crate::input::laser_package(root) {
        crate::query_support::source_paths(root, true)?
    } else {
        vec![path.into()]
    };
    Compilation::load(&paths, true)
}

pub(crate) fn refuse_ghost(path: &str, out: &mut Output<'_>) -> Result<i32, String> {
    let c = load(path)?;
    c.diagnostics(out);
    out.diagnostic(
        &Diagnostic::error(
            "E_UNSUPPORTED",
            c.files[0].span,
            "native ghost execution is unsupported; use Pilot --ghost",
        ),
        &c.inputs.sources,
        &c.inputs.revision,
    );
    Ok(1)
}

/// Builds the package, reporting diagnostics and the build record. `None`
/// means the build did not produce a binary and the reason was reported.
fn compile(
    c: &Compilation,
    emitter: Emitter,
    mode: Mode,
    out_dir: Option<&Path>,
    out: &mut Output<'_>,
) -> Result<Option<Built>, String> {
    c.diagnostics(out);
    let Some(tables) = c.tables.as_ref().filter(|_| c.errors() == 0) else {
        return Ok(None);
    };
    let dir = match out_dir {
        Some(d) => d.to_path_buf(),
        None => std::env::temp_dir().join("laser-native").join(
            c.inputs
                .revision
                .trim_start_matches("sha256:")
                .get(..16)
                .unwrap_or("program"),
        ),
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    match laser_native::build(&c.files, tables, emitter, mode, &dir) {
        Ok(built) => {
            let mut r = record("build", &c.inputs.revision);
            r.set("target", "native");
            r.set("emitter", emitter.name());
            r.set("mode", if mode == Mode::Main { "main" } else { "tests" });
            r.set("binary", built.binary.display().to_string());
            r.set("source", built.source.display().to_string());
            let size = std::fs::metadata(&built.binary)
                .map(|m| m.len())
                .unwrap_or(0);
            r.set("binary_bytes", size as i64);
            let mut phases = Json::object();
            for (name, time) in &built.phases {
                phases.set(*name, time.as_secs_f64() * 1000.0);
            }
            r.set("phases_ms", phases);
            out.emit(r);
            Ok(Some(built))
        }
        Err(BuildError::Unsupported(items)) => {
            for u in items {
                let d = Diagnostic::error(
                    "E_UNSUPPORTED",
                    u.span,
                    format!("the native target does not yet lower {}", u.what),
                );
                out.diagnostic(&d, &c.inputs.sources, &c.inputs.revision);
            }
            Ok(None)
        }
        Err(BuildError::Toolchain(message)) => Err(message),
    }
}

pub(crate) fn build(
    path: &str,
    emitter: Emitter,
    out_dir: Option<&str>,
    out: &mut Output<'_>,
) -> Result<i32, String> {
    let started = Instant::now();
    let c = load(path)?;
    let root = Path::new(path);
    let root = enclosing_package(if root.is_dir() {
        root
    } else {
        root.parent().unwrap_or(Path::new("."))
    });
    let default_dir = root.join("target/native");
    let dir = out_dir.map(Path::new).unwrap_or(&default_dir);
    let built = compile(&c, emitter, Mode::Main, Some(dir), out)?;
    let mut r = record("summary", &c.inputs.revision);
    r.set("command", "build");
    r.set("errors", c.errors() as i64);
    r.set("elapsed_ms", started.elapsed().as_millis() as i64);
    if let Some(built) = &built {
        r.set("binary", built.binary.display().to_string());
    }
    out.emit(r);
    Ok(i32::from(built.is_none()))
}

pub(crate) fn test(
    path: &str,
    filter: Option<&str>,
    emitter: Emitter,
    out: &mut Output<'_>,
) -> Result<i32, String> {
    let started = Instant::now();
    let c = load(path)?;
    let Some(built) = compile(&c, emitter, Mode::Tests, None, out)? else {
        let mut r = record("summary", &c.inputs.revision);
        r.set("command", "test");
        r.set("passed", 0i64);
        r.set("failed", 0i64);
        r.set("errors", c.errors().max(1));
        r.set("elapsed_ms", started.elapsed().as_millis() as i64);
        out.emit(r);
        return Ok(1);
    };
    let (mut passed, mut failed) = (0usize, 0usize);
    let incomplete: Vec<_> = c
        .files
        .iter()
        .flat_map(|f| &f.items)
        .filter_map(|item| crate::test_support::incomplete(&c, item))
        .collect();
    for (index, name) in built.tests.iter().enumerate() {
        if filter.is_some_and(|f| !name.contains(f)) {
            continue;
        }
        let def = Some(built.test_defs[index]);
        // Pilot does not run a test with an incomplete closure; neither do we.
        if let Some(report) = incomplete.iter().find(|r| r.def == def) {
            failed += 1;
            let mut r = record("test", &c.inputs.revision);
            if let Some(claims) = crate::test_support::claims(&c, def, false) {
                r.set("claims", claims);
            }
            r.set("name", name.as_str());
            r.set("status", "incomplete");
            r.set(
                "message",
                report.message.clone().map(Json::from).unwrap_or(Json::Null),
            );
            r.set("span", Json::Null);
            out.emit(r);
            continue;
        }
        let outcome = laser_native::run_test(&built.binary, index);
        // Pilot's status names, so the two runs compare record for record.
        let status = match outcome.status.as_str() {
            "passed" => "passed",
            "trap" => "trap",
            _ => "failed",
        };
        if status == "passed" {
            passed += 1;
        } else {
            failed += 1;
        }
        let mut r = record("test", &c.inputs.revision);
        if let Some(claims) = crate::test_support::claims(&c, def, false) {
            r.set("claims", claims);
        }
        r.set("name", name.as_str());
        r.set("status", status);
        r.set(
            "message",
            match (&outcome.code, &outcome.message) {
                (Some(code), Some(m)) => Json::from(format!("{code}: {m}")),
                _ => Json::Null,
            },
        );
        r.set("span", Json::Null);
        r.set("elapsed_ms", outcome.elapsed.as_secs_f64() * 1000.0);
        out.emit(r);
    }
    let mut r = record("summary", &c.inputs.revision);
    r.set("command", "test");
    r.set("passed", passed);
    r.set("failed", failed);
    r.set("errors", c.errors());
    r.set("elapsed_ms", started.elapsed().as_millis() as i64);
    out.emit(r);
    Ok(i32::from(failed != 0))
}

/// The nearest directory at or above `start` holding a Laser `package.json`;
/// `start` itself when there is none (a standalone file outside a package).
fn enclosing_package(start: &Path) -> std::path::PathBuf {
    let mut dir = start;
    loop {
        if let Ok(text) = std::fs::read_to_string(dir.join("package.json")) {
            // A Laser package declares a top-level `"laser"` key; a dependency
            // merely named laser-something does not.
            let has_laser_key = text
                .split('"')
                .collect::<Vec<_>>()
                .windows(3)
                .any(|w| w[1] == "laser" && w[2].trim_start().starts_with(':'));
            if has_laser_key {
                return dir.to_path_buf();
            }
        }
        match dir.parent() {
            Some(parent) if parent != dir => dir = parent,
            _ => return start.to_path_buf(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(label: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("laser-cli-native-{label}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("package.json"),
            r#"{"name":"t","laser":{"edition":"2026","profile":"systems"}}"#,
        )
        .unwrap();
        for (name, text) in files {
            std::fs::write(dir.join(name), text).unwrap();
        }
        dir
    }

    fn try_native(
        c: &Compilation,
        emitter: Emitter,
        mode: Mode,
        label: &str,
    ) -> Result<Built, BuildError> {
        let dir = std::env::temp_dir().join(format!(
            "laser-cli-native-out-{label}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        laser_native::build(&c.files, c.tables.as_ref().unwrap(), emitter, mode, &dir)
    }

    fn native(c: &Compilation, emitter: Emitter, mode: Mode, label: &str) -> Built {
        match try_native(c, emitter, mode, label) {
            Ok(b) => b,
            Err(BuildError::Unsupported(u)) => panic!("{u:?}"),
            Err(BuildError::Toolchain(t)) => panic!("{t}"),
        }
    }

    /// Status and failure code per test, the part both executors must agree on.
    fn verdicts(pairs: impl Iterator<Item = (String, String, Option<String>)>) -> Vec<String> {
        let mut out: Vec<_> = pairs
            .map(|(name, status, code)| format!("{name}: {status} {}", code.unwrap_or_default()))
            .collect();
        out.sort();
        out
    }

    // Pilot is the reference executor: native verdicts must equal its, for
    // the key encoder and every lockstep program in tests/native.
    #[test]
    fn native_test_verdicts_equal_pilot() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut inputs = vec![root.join("examples/key_encoder")];
        let mut programs: Vec<_> = std::fs::read_dir(root.join("tests/native"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "lsr"))
            .collect();
        programs.sort();
        inputs.extend(programs);
        for fixture in [
            "collections/build9_lists",
            "capabilities/native_fakes",
            "numeric/integer_parse",
            "collections/list_slice",
            "collections/list_slice_bounds",
            "collections/list_slice_order",
            "numeric/try_from",
            "numeric/try_from_float",
            "numeric/alias_cast",
            "numeric/i53_shift_width",
            "frozen/iteration",
            "frozen/get",
            "specification/callback_known",
            "specification/callback_callsite",
            "specification/decreases_labeled_reentry",
            "specification/decreases_continue_same",
            "specification/decreases_condition_labeled_break",
        ] {
            inputs.push(root.join(format!("tests/conformance/{fixture}.lsr")));
        }
        for input in inputs {
            let label = input.file_stem().unwrap().to_string_lossy().to_string();
            let source = if input.is_file() {
                std::fs::read_to_string(&input).unwrap()
            } else {
                String::new()
            };
            let refusal = source
                .lines()
                .find_map(|l| l.strip_prefix("// Native: E_UNSUPPORTED "));
            let pilot_expected = source.lines().find_map(|l| l.strip_prefix("// Pilot: "));
            let c = load(input.to_str().unwrap()).unwrap();
            assert_eq!(c.errors(), 0, "{label}");
            let pilot = verdicts(
                crate::test_support::reports(&c, None, None)
                    .into_iter()
                    .map(|r| {
                        let code = r
                            .message
                            .as_deref()
                            .and_then(|m| m.split(':').next())
                            .map(str::to_string);
                        (r.name, r.status, code.filter(|c| c.starts_with("E_")))
                    }),
            );
            assert!(!pilot.is_empty(), "{label} has no tests");
            if let Some(expected) = pilot_expected {
                assert!(
                    pilot
                        .iter()
                        .all(|v| v.trim_end().ends_with(&format!(": {expected}"))),
                    "{label}: {pilot:?}"
                );
            }
            assert!(
                refusal.is_none() || pilot_expected.is_some(),
                "{label}: refusal needs a Pilot verdict"
            );
            for emitter in [Emitter::C, Emitter::Rust] {
                let result = try_native(
                    &c,
                    emitter,
                    Mode::Tests,
                    &format!("{label}-{}", emitter.name()),
                );
                let built = match (refusal, result) {
                    (Some(expected), Err(BuildError::Unsupported(items))) => {
                        assert!(
                            items.iter().any(|u| u.what.contains(expected)),
                            "{label} {}: {items:?}",
                            emitter.name()
                        );
                        continue;
                    }
                    (Some(_), Ok(_)) => {
                        panic!("{label} {} must report E_UNSUPPORTED", emitter.name())
                    }
                    (_, Err(BuildError::Unsupported(items))) => panic!("{label}: {items:?}"),
                    (_, Err(BuildError::Toolchain(t))) => panic!("{label}: {t}"),
                    (None, Ok(built)) => built,
                };
                let got = verdicts(built.tests.iter().enumerate().map(|(i, name)| {
                    let o = laser_native::run_test(&built.binary, i);
                    (name.clone(), o.status, o.code)
                }));
                assert_eq!(got, pilot, "{label} {}", emitter.name());
            }
        }
    }

    #[test]
    fn native_lexer_public_goldens_and_test_refusals() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let c = load(root.join("ladder/02-lexer/laser").to_str().unwrap()).unwrap();
        assert_eq!(c.errors(), 0);
        let pilot = crate::test_support::reports(&c, None, None);
        assert_eq!(pilot.len(), 28);
        assert!(pilot.iter().all(|r| r.status == "passed"));
        let mut fixtures: Vec<_> = std::fs::read_dir(root.join("ladder/02-lexer/fixtures/public"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "exact"))
            .collect();
        fixtures.sort();
        assert_eq!(fixtures.len(), 23);
        for emitter in [Emitter::C, Emitter::Rust] {
            match try_native(
                &c,
                emitter,
                Mode::Tests,
                &format!("lexer-tests-{}", emitter.name()),
            ) {
                Err(BuildError::Unsupported(items)) => {
                    assert!(
                        items.iter().any(|u| u.what.contains("trace.value")),
                        "{items:?}"
                    );
                }
                _ => panic!("lexer tracing must remain refused"),
            }
            let mut selected = c.files.clone();
            for file in &mut selected {
                file.items.retain(|item| match &item.kind {
                    laser_syntax::ast::ItemKind::Test(t) => t.name != "benchmark",
                    _ => true,
                });
            }
            let dir = package(&format!("lexer-pure-{}", emitter.name()), &[]);
            let tests = match laser_native::build(
                &selected,
                c.tables.as_ref().unwrap(),
                emitter,
                Mode::Tests,
                &dir,
            ) {
                Ok(b) => b,
                Err(BuildError::Unsupported(items)) => panic!("{items:?}"),
                Err(BuildError::Toolchain(message)) => panic!("{message}"),
            };
            assert_eq!(tests.tests.len(), 27);
            for i in 0..tests.tests.len() {
                let result = laser_native::run_test(&tests.binary, i);
                assert_eq!(
                    result.status,
                    "passed",
                    "{} {}: {:?}",
                    emitter.name(),
                    tests.tests[i],
                    result.message
                );
            }
            let built = native(
                &c,
                emitter,
                Mode::Main,
                &format!("lexer-main-{}", emitter.name()),
            );
            for fixture in &fixtures {
                let output = std::process::Command::new(&built.binary)
                    .env("LEXER_INPUT", fixture.canonicalize().unwrap())
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{} {}: {}",
                    emitter.name(),
                    fixture.display(),
                    String::from_utf8_lossy(&output.stderr)
                );
                assert_eq!(
                    output.stdout,
                    std::fs::read(fixture.with_extension("jsonl")).unwrap(),
                    "{} {}",
                    emitter.name(),
                    fixture.display()
                );
            }
        }
    }

    #[test]
    fn native_parser_goldens_and_test_refusals() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let path = root.join("ladder/04-parser/laser");
        let c = load(path.to_str().unwrap()).unwrap();
        assert_eq!(c.errors(), 0);
        let pilot = crate::test_support::reports(&c, None, None);
        assert_eq!(pilot.len(), 46);
        assert!(pilot.iter().all(|r| r.status == "passed"));
        let mut selected = c.files.clone();
        for file in &mut selected {
            file.items.retain(|item| match &item.kind {
                laser_syntax::ast::ItemKind::Test(t) => {
                    t.name != "benchmark" && t.name != "parser benchmark"
                }
                _ => true,
            });
        }
        let selected_names: Vec<_> = selected
            .iter()
            .flat_map(|f| &f.items)
            .filter_map(|i| match &i.kind {
                laser_syntax::ast::ItemKind::Test(t) => Some(t.name.as_str()),
                _ => None,
            })
            .collect();
        let expected = verdicts(
            pilot
                .iter()
                .filter(|r| selected_names.contains(&r.name.as_str()))
                .map(|r| (r.name.clone(), r.status.clone(), None)),
        );
        assert_eq!(expected.len(), 44);
        let mut fixtures = vec![];
        for group in ["public", "withheld"] {
            fixtures.extend(
                std::fs::read_dir(root.join(format!("ladder/04-parser/fixtures/{group}")))
                    .unwrap()
                    .map(|e| e.unwrap().path())
                    .filter(|p| p.extension().is_some_and(|e| e == "exact")),
            );
        }
        fixtures.sort();
        assert_eq!(fixtures.len(), 50);
        let program = laser_pilot::session::checked_program(&c.files, c.tables.as_ref().unwrap());
        let dump = program.names["dump"];
        let pilot_outputs: Vec<_> = fixtures
            .iter()
            .map(|fixture| {
                let src = std::fs::read_to_string(fixture).unwrap();
                let mut world = laser_pilot::World::new("parser-native-lockstep", false);
                program.configure_world(&mut world);
                let mut scheduler = laser_pilot::Scheduler::new(world);
                let program = program.clone();
                let task = scheduler
                    .spawn_root(Box::new(move |cx| {
                        laser_pilot::eval::Evaluator::new(program, cx)
                            .run_function(dump, vec![laser_pilot::value::Value::string(src)])
                    }))
                    .unwrap();
                scheduler.run_until_idle().unwrap();
                let value = scheduler.result(task).unwrap().as_ref().unwrap();
                format!("{}\n", value.as_str().unwrap()).into_bytes()
            })
            .collect();
        let mut outputs = vec![];
        for emitter in [Emitter::C, Emitter::Rust] {
            match try_native(
                &c,
                emitter,
                Mode::Tests,
                &format!("parser-refusal-{}", emitter.name()),
            ) {
                Err(BuildError::Unsupported(items)) => {
                    for refusal in ["trace.value"] {
                        assert!(items.iter().any(|u| u.what.contains(refusal)), "{items:?}");
                    }
                }
                _ => panic!("parser tracing must remain refused"),
            }
            let dir = package(&format!("parser-pure-{}", emitter.name()), &[]);
            let tests = match laser_native::build(
                &selected,
                c.tables.as_ref().unwrap(),
                emitter,
                Mode::Tests,
                &dir,
            ) {
                Ok(built) => built,
                Err(BuildError::Unsupported(items)) => panic!("{items:?}"),
                Err(BuildError::Toolchain(message)) => panic!("{message}"),
            };
            let got = verdicts(tests.tests.iter().enumerate().map(|(i, name)| {
                let o = laser_native::run_test(&tests.binary, i);
                (name.clone(), o.status, o.code)
            }));
            assert_eq!(got, expected, "{}", emitter.name());
            let main = native(
                &c,
                emitter,
                Mode::Main,
                &format!("parser-main-{}", emitter.name()),
            );
            let mut mismatches = vec![];
            let mut actual = vec![];
            for fixture in &fixtures {
                let output = std::process::Command::new(&main.binary)
                    .env("LEXER_INPUT", fixture.canonicalize().unwrap())
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{} {}: {}",
                    emitter.name(),
                    fixture.display(),
                    String::from_utf8_lossy(&output.stderr)
                );
                if output.stdout != std::fs::read(fixture.with_extension("json")).unwrap() {
                    mismatches.push(fixture.file_stem().unwrap().to_string_lossy().to_string());
                }
                actual.push(output.stdout);
            }
            // These are fresh-author parser defects, also reproduced by Pilot;
            // do not silently bless changed goldens to hide them.
            assert_eq!(
                mismatches,
                ["e09_reserved_value", "e13_list_missing_comma", "e17_depth"]
            );
            assert_eq!(actual, pilot_outputs, "{}", emitter.name());
            outputs.push(actual);
        }
        assert_eq!(outputs[0], outputs[1]);
    }

    #[test]
    fn native_host_main_matches_pilot() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let dir = package("host-main", &[]);
        let data = "é\0bytes\n";
        let data_dir = dir.join("target/data");
        std::fs::create_dir_all(&data_dir).unwrap();
        std::fs::write(data_dir.join("source"), data).unwrap();
        struct RestoreSearch(std::path::PathBuf);
        impl Drop for RestoreSearch {
            fn drop(&mut self) {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ =
                        std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
                }
            }
        }
        let _restore = RestoreSearch(data_dir.join("search-only"));
        let mut text = std::fs::read_to_string(root.join("tests/native/host.lsr"))
            .unwrap()
            .replace("/__native_fixture_root__", data_dir.to_str().unwrap())
            .replace(
                "__native_eloop_message__",
                &std::io::Error::from_raw_os_error(if cfg!(target_os = "macos") { 62 } else { 40 })
                    .to_string(),
            );
        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt, symlink};
            std::fs::create_dir_all(data_dir.join("search-only")).unwrap();
            std::fs::write(data_dir.join("search-only/source"), "searchable").unwrap();
            std::fs::set_permissions(
                data_dir.join("search-only"),
                std::fs::Permissions::from_mode(0o111),
            )
            .unwrap();
            std::fs::create_dir_all(data_dir.join("a/b")).unwrap();
            std::fs::create_dir_all(data_dir.join("a-b")).unwrap();
            let limit = if cfg!(target_os = "macos") { 32 } else { 40 };
            for (name, count) in [("below-limit", limit - 1), ("above-limit", limit + 1)] {
                for i in 0..count {
                    let link = if i == 0 {
                        name.into()
                    } else {
                        format!("{name}-{i}")
                    };
                    let target = if i + 1 == count {
                        "source".into()
                    } else {
                        format!("{name}-{}", i + 1)
                    };
                    symlink(target, data_dir.join(link)).unwrap();
                }
            }
            symlink("../missing", data_dir.join("dangling-escape")).unwrap();
            std::fs::write(dir.join("target/outside"), "outside").unwrap();
            std::fs::create_dir_all(dir.join("target/outside-dir")).unwrap();
            std::fs::write(dir.join("target/outside-dir/secret"), "outside").unwrap();
            std::fs::create_dir_all(data_dir.join("sub")).unwrap();
            std::fs::write(data_dir.join("sub/secret"), "inside").unwrap();
            symlink("../outside-dir", data_dir.join("escape-dir")).unwrap();
            symlink("../source", data_dir.join("sub/up")).unwrap();
            symlink(data_dir.join("sub"), data_dir.join("absolute-sub")).unwrap();
            symlink("../../outside", data_dir.join("sub/escape-up")).unwrap();
            symlink("source", data_dir.join("link")).unwrap();
            symlink("../outside", data_dir.join("escape")).unwrap();
            let checks = format!(
                r#"
              let dir = caps.fs.read_dir("{}").unwrap()
              assert dir.read("link").unwrap() == dir.read("source").unwrap()
              assert dir.read("escape").err() == Some(FsError.Escapes)
              assert dir.read("escape-dir/secret").err() == Some(FsError.Escapes)
              assert dir.read("sub/escape-up").err() == Some(FsError.Escapes)
              assert dir.read("sub/up").unwrap() == dir.read("source").unwrap()
              assert dir.read("absolute-sub/secret").unwrap() == dir.read("sub/secret").unwrap()
            "#,
                data_dir.display()
            );
            text = text.replace("// HOST_LINK_CHECKS", &checks);
        }
        std::fs::write(dir.join("main.lsr"), &text).unwrap();
        let c = load(dir.to_str().unwrap()).unwrap();
        assert_eq!(c.errors(), 0, "{:?} {:?}", c.parse_diags, c.check_diags);
        let mut diags = laser_core::diag::Diagnostics::new();
        let pilot = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
        assert_eq!(pilot.status, "ok", "{:?}", diags.items);
        assert_eq!(pilot.stdout, data);
        // Pilot and native share the checker: the pair has no language-level
        // ordering verdict. Keep that refusal while testing the runtime byte
        // comparison directly in laser-native's host regression.
        std::fs::write(dir.join("main.lsr"), text.replace("// ORDER: ", "")).unwrap();
        let order = load(dir.to_str().unwrap()).unwrap();
        assert!(order.errors() > 0);
        assert!(
            order.check_diags.items.iter().any(|d| {
                d.code == "E_MISSING_BOUND" && d.message == "Dir requires trait bound Ord"
            }),
            "{:?}",
            order.check_diags
        );
        for emitter in [Emitter::C, Emitter::Rust] {
            let built = native(
                &c,
                emitter,
                Mode::Main,
                &format!("host-main-{}", emitter.name()),
            );
            let output = std::process::Command::new(&built.binary).output().unwrap();
            assert!(
                output.status.success(),
                "{}: {}",
                emitter.name(),
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(output.stdout, pilot.stdout.as_bytes(), "{}", emitter.name());
        }
    }

    // A standalone executable prints exactly what `laser run` prints.
    #[test]
    fn fake_authority_in_main_matches_pilot() {
        let text = include_str!("../../../tests/native/build9_fake_main.lsr");
        let dir = package("build9-fake-main", &[("main.lsr", text)]);
        let c = load(dir.to_str().unwrap()).unwrap();
        assert_eq!(c.errors(), 0);
        let mut diags = laser_core::diag::Diagnostics::new();
        let pilot = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
        assert_eq!(pilot.status, "ok", "{:?}", diags.items);
        assert!(pilot.stdout.is_empty());
        for emitter in [Emitter::C, Emitter::Rust] {
            let built = native(
                &c,
                emitter,
                Mode::Main,
                &format!("build9-fake-main-{}", emitter.name()),
            );
            let run = std::process::Command::new(&built.binary).output().unwrap();
            assert!(
                run.status.success(),
                "{}",
                String::from_utf8_lossy(&run.stderr)
            );
            assert_eq!(run.stdout, pilot.stdout.as_bytes());
        }
    }

    #[test]
    fn native_main_stdout_equals_pilot() {
        let codec = std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/key_encoder/codec.lsr"),
        )
        .unwrap();
        let main = "#[profile(systems)]\nfn main(caps: Caps) {\n  let values = [Value.Null, Value.Bool(true), Value.Int(-42), Value.String(\"k\\0n\")]\n  let mut out: List<u8> = List.empty()\n  encode(values, out)\n  let mut line = \"\"\n  for byte in out {\n    line = line.concat(byte.to_string()).concat(\" \")\n  }\n  caps.console.print(line.concat(\"\\n\"))\n  match decode(out) {\n    Some(back) => caps.console.print(if back == values { \"same\\n\" } else { \"differs\\n\" }),\n    None => caps.console.print(\"refused\\n\"),\n  }\n}\n";
        let dir = package("main", &[("codec.lsr", &codec), ("main.lsr", main)]);
        let c = load(dir.to_str().unwrap()).unwrap();
        assert_eq!(c.errors(), 0);
        let mut diags = laser_core::diag::Diagnostics::new();
        let pilot = laser_pilot::run_main(&c.files, c.tables.as_ref().unwrap(), &mut diags);
        assert_eq!(pilot.status, "ok");
        assert!(pilot.stdout.ends_with("same\n"), "{}", pilot.stdout);
        for emitter in [Emitter::C, Emitter::Rust] {
            let built = native(&c, emitter, Mode::Main, &format!("main-{}", emitter.name()));
            let output = std::process::Command::new(&built.binary).output().unwrap();
            assert!(output.status.success());
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                pilot.stdout,
                "{}",
                emitter.name()
            );
        }
    }
}

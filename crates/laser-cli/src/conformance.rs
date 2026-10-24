//! @ref LLP 0007#acceptance-list — independent fixtures, all failures in one run
//! Run fixtures compare structured records separately from application stdout.
//! `//! stdout: "text\n"` is a JSON string; otherwise the value is a path
//! relative to the fixture. Omission expects empty stdout. Bytes are exact.
use crate::output::record;
use laser_core::Json;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expectation {
    Ok,
    Error(String, Option<(u32, u32)>),
    Trap(String),
    Incomplete,
    Failed,
}
#[derive(Clone, Debug)]
pub struct Fixture {
    pub path: PathBuf,
    pub area: String,
    pub name: String,
    pub mode: String,
    pub expect: Vec<Expectation>,
    pub unverified: bool,
    pub stdout: Option<String>,
    pub ghost: bool,
}

fn expectation(text: &str) -> Result<Expectation, String> {
    if text == "ok" {
        return Ok(Expectation::Ok);
    }
    if text == "incomplete" {
        return Ok(Expectation::Incomplete);
    }
    if text == "failed" {
        return Ok(Expectation::Failed);
    }
    if let Some(code) = text.strip_prefix("trap ") {
        if valid_code(code) {
            return Ok(Expectation::Trap(code.into()));
        }
    }
    if let Some(code) = text.strip_prefix("error ") {
        let (code, location) = if let Some((code, loc)) = code.split_once('@') {
            let (line, col) = loc.split_once(':').ok_or("expected @line:col")?;
            let line = line.parse::<u32>().map_err(|_| "invalid line")?;
            let col = col.parse::<u32>().map_err(|_| "invalid column")?;
            if line == 0 || col == 0 {
                return Err("locations are one-based".into());
            }
            (code, Some((line, col)))
        } else {
            (code, None)
        };
        if valid_code(code) {
            return Ok(Expectation::Error(code.into(), location));
        }
    }
    Err(format!("invalid expectation `{text}`"))
}
fn valid_code(code: &str) -> bool {
    code.starts_with("E_")
        && code[2..]
            .chars()
            .all(|c| c.is_ascii_uppercase() || c == '_')
        && code.len() > 2
}

pub fn parse_fixture(path: PathBuf, root: &Path, text: &str) -> Result<Fixture, String> {
    let mut mode = None;
    let mut expect = Vec::new();
    let mut note = false;
    let mut unverified = false;
    let mut stdout = None;
    let mut ghost = false;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let Some(header) = line.strip_prefix("//! ") else {
            break;
        };
        if let Some(value) = header.strip_prefix("mode: ") {
            if mode.is_some() || !matches!(value, "check" | "run" | "test") {
                return Err("invalid or duplicate mode".into());
            }
            mode = Some(value.to_string());
        } else if let Some(value) = header.strip_prefix("expect: ") {
            expect.push(expectation(value)?);
        } else if let Some(value) = header.strip_prefix("note: ") {
            note |= !value.is_empty();
        } else if header == "ghost: true" && !ghost {
            ghost = true;
        } else if header == "status: unverified" {
            unverified = true;
        } else if let Some(value) = header.strip_prefix("stdout: ") {
            if stdout.is_some() || value.is_empty() {
                return Err("invalid or duplicate stdout expectation".into());
            }
            if value.starts_with('"')
                && Json::parse(value)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .is_none()
            {
                return Err("inline stdout must be a JSON string".into());
            }
            stdout = Some(value.to_owned());
        } else {
            return Err(format!("unknown fixture header `{header}`"));
        }
    }
    if expect.is_empty() || !note {
        return Err("fixture requires expect and note headers".into());
    }
    if expect.len() > 1 && !expect.iter().all(|e| matches!(e, Expectation::Error(..))) {
        return Err("only error expectations may repeat".into());
    }
    if stdout.is_some() && mode.as_deref() != Some("run") {
        return Err("stdout expectations require run mode".into());
    }
    let relative = path.strip_prefix(root).unwrap_or(&path);
    let area = relative
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .to_string_lossy()
        .replace('\\', "/");
    let name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    Ok(Fixture {
        path,
        area,
        name,
        mode: mode.ok_or("fixture requires mode header")?,
        expect,
        unverified,
        stdout,
        ghost,
    })
}

pub fn discover(root: &Path) -> Result<Vec<Fixture>, String> {
    let mut paths = Vec::new();
    let mut errors = Vec::new();
    fn walk(path: &Path, paths: &mut Vec<PathBuf>, errors: &mut Vec<String>) {
        match fs::symlink_metadata(path) {
            Ok(m) if m.file_type().is_symlink() => {
                errors.push(format!("{}: fixture symlink refused", path.display()))
            }
            Ok(m) if m.is_dir() => match fs::read_dir(path) {
                Ok(entries) => {
                    for entry in entries {
                        match entry {
                            Ok(e) => walk(&e.path(), paths, errors),
                            Err(e) => errors.push(e.to_string()),
                        }
                    }
                }
                Err(e) => errors.push(format!("{}: {e}", path.display())),
            },
            Ok(m) if m.is_file() && path.extension().is_some_and(|e| e == "lsr") => {
                paths.push(path.to_path_buf())
            }
            Ok(_) => {}
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
    walk(root, &mut paths, &mut errors);
    paths.sort();
    let mut fixtures = Vec::new();
    for path in paths {
        match fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|text| parse_fixture(path.clone(), root, &text))
        {
            Ok(f) => fixtures.push(f),
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
    if errors.is_empty() {
        Ok(fixtures)
    } else {
        Err(errors.join("\n"))
    }
}

fn expect_text(expect: &Expectation) -> String {
    match expect {
        Expectation::Ok => "ok".into(),
        Expectation::Incomplete => "incomplete".into(),
        Expectation::Failed => "failed".into(),
        Expectation::Trap(c) => format!("trap {c}"),
        Expectation::Error(c, p) => format!(
            "error {c}{}",
            p.map(|(l, c)| format!("@{l}:{c}")).unwrap_or_default()
        ),
    }
}
pub fn listing(fixtures: &[Fixture], revision: &str) -> Vec<Json> {
    let mut areas = BTreeMap::<String, i64>::new();
    let mut modes = BTreeMap::<String, i64>::new();
    let mut expectations = BTreeMap::<String, i64>::new();
    let items = fixtures
        .iter()
        .map(|f| {
            *areas.entry(f.area.clone()).or_default() += 1;
            *modes.entry(f.mode.clone()).or_default() += 1;
            for e in &f.expect {
                *expectations.entry(expect_text(e)).or_default() += 1;
            }
            let mut r = Json::object();
            r.set("area", f.area.clone());
            r.set("name", f.name.clone());
            r.set("mode", f.mode.clone());
            r.set(
                "expect",
                Json::Array(
                    f.expect
                        .iter()
                        .map(|e| Json::from(expect_text(e)))
                        .collect(),
                ),
            );
            r.set(
                "status",
                if f.unverified {
                    "unverified"
                } else {
                    "verified"
                },
            );
            r
        })
        .collect();
    let counts = |map: BTreeMap<String, i64>| {
        let mut r = Json::object();
        for (key, n) in map {
            r.set(key, n);
        }
        r
    };
    let mut r = record("query", revision);
    r.set("query", "fixtures");
    r.set("items", Json::Array(items));
    r.set("total", fixtures.len());
    r.set(
        "unverified",
        fixtures.iter().filter(|f| f.unverified).count(),
    );
    r.set("areas", counts(areas));
    r.set("modes", counts(modes));
    r.set("expectations", counts(expectations));
    vec![r]
}

pub fn normalize(value: &Json) -> Json {
    fn sorted(value: &Json) -> Json {
        match value {
            Json::Object(fields) => {
                let mut fields = fields
                    .iter()
                    .map(|(k, v)| (k.clone(), sorted(v)))
                    .collect::<Vec<_>>();
                fields.sort_by(|a, b| a.0.cmp(&b.0));
                Json::Object(fields)
            }
            Json::Array(items) => Json::Array(items.iter().map(sorted).collect()),
            value => value.clone(),
        }
    }
    let mut value = sorted(value);
    if let Json::Object(fields) = &mut value {
        fields.retain(|(key, _)| key != "revision" && key != "elapsed_ms");
    }
    value
}
fn records(text: &str) -> Result<Vec<Json>, String> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .enumerate()
        .map(|(n, line)| {
            let value = Json::parse(line).map_err(|e| format!("records line {}: {e:?}", n + 1))?;
            if value.as_object().is_none() {
                return Err(format!("records line {} is not an object", n + 1));
            }
            Ok(normalize(&value))
        })
        .collect()
}
pub fn compare(fixture: &Fixture, exit: i32, record_text: &str) -> Result<(), String> {
    let actual = records(record_text)?;
    let mut errors = expectation_errors(fixture, exit, &actual);
    if fixture.mode != "check" {
        match golden(fixture) {
            Ok(expected) if actual != expected => errors.push(format!(
                "records differ\nexpected: {}\nactual: {}",
                Json::Array(expected).to_string_compact(),
                Json::Array(actual).to_string_compact()
            )),
            Ok(_) => {}
            Err(e) => errors.push(e),
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

fn compare_stdout(fixture: &Fixture, actual: &[u8]) -> Result<(), String> {
    if fixture.mode != "run" {
        return Ok(());
    }
    let expected = match fixture.stdout.as_deref() {
        None => Vec::new(),
        Some(value) if value.starts_with('"') => Json::parse(value)
            .map_err(|e| format!("invalid stdout string: {e:?}"))?
            .as_str()
            .ok_or("stdout must be a string")?
            .as_bytes()
            .to_vec(),
        Some(value) => {
            let path = fixture.path.parent().unwrap_or(Path::new(".")).join(value);
            fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?
        }
    };
    if expected == actual {
        Ok(())
    } else {
        Err(format!(
            "application stdout differs\nexpected: {expected:?}\nactual: {actual:?}"
        ))
    }
}

fn golden(fixture: &Fixture) -> Result<Vec<Json>, String> {
    let path = fixture.path.with_extension("expected.jsonl");
    records(&fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?)
}

fn expectation_errors(fixture: &Fixture, exit: i32, actual: &[Json]) -> Vec<String> {
    let field =
        |r: &Json, key: &str, expected: &str| r.get(key).and_then(Json::as_str) == Some(expected);
    let mut errors = Vec::new();
    if fixture
        .expect
        .iter()
        .all(|e| matches!(e, Expectation::Error(..)))
    {
        let expected_exit = if fixture.mode == "run" { 2 } else { 1 };
        if exit != expected_exit {
            errors.push(format!("expected exit {expected_exit}, got {exit}"));
        }
        let mut diags = actual
            .iter()
            .filter(|r| field(r, "kind", "diagnostic") && field(r, "severity", "error"))
            .collect::<Vec<_>>();
        // A broad expectation must not consume the only diagnostic at a required position.
        let mut expected = fixture.expect.iter().collect::<Vec<_>>();
        expected.sort_by_key(|e| !matches!(e, Expectation::Error(_, Some(_))));
        for e in expected {
            let Expectation::Error(code, position) = e else {
                unreachable!()
            };
            if let Some(index) = diags.iter().position(|d| {
                field(d, "code", code)
                    && position.is_none_or(|(line, col)| {
                        d.get("span")
                            .and_then(|s| s.get("start"))
                            .and_then(Json::as_array)
                            .is_some_and(|p| {
                                p.len() == 2
                                    && p[0].as_i64() == Some(line as i64)
                                    && p[1].as_i64() == Some(col as i64)
                            })
                    })
            }) {
                diags.remove(index);
            } else {
                errors.push(format!("missing {}", expect_text(e)));
            }
        }
        for d in diags {
            errors.push(format!("unexpected diagnostic {}", d.to_string_compact()));
        }
    } else {
        let expected = &fixture.expect[0];
        let expected_exit = expected_exit(fixture);
        if exit != expected_exit {
            errors.push(format!("expected exit {expected_exit}, got {exit}"));
        }
        match expected {
            Expectation::Ok => {
                if actual.iter().any(|r| {
                    (field(r, "kind", "diagnostic") && field(r, "severity", "error"))
                        || r.get("status").and_then(Json::as_str).is_some_and(|s| {
                            matches!(
                                s,
                                "failed" | "trap" | "incomplete" | "error" | "not_implemented"
                            )
                        })
                }) {
                    errors.push("expected success, got an error or non-success result".into());
                }
                let terminal = match fixture.mode.as_str() {
                    "check" => actual.iter().any(|r| {
                        field(r, "kind", "summary")
                            && field(r, "command", "check")
                            && r.get("errors").and_then(Json::as_i64) == Some(0)
                    }),
                    "run" => actual
                        .iter()
                        .any(|r| field(r, "kind", "run") && field(r, "status", "ok")),
                    _ => actual
                        .iter()
                        .any(|r| field(r, "kind", "test") && field(r, "status", "passed")),
                };
                if !terminal {
                    errors.push("missing successful terminal result".into());
                }
            }
            Expectation::Trap(code) => {
                if !actual
                    .iter()
                    .any(|r| field(r, "kind", "trap") && field(r, "code", code))
                {
                    errors.push(format!("missing trap {code}"));
                }
                if !actual.iter().any(|r| {
                    (field(r, "kind", "run") && field(r, "status", "trap"))
                        || (field(r, "kind", "test")
                            && (field(r, "status", "failed") || field(r, "status", "trap")))
                }) {
                    errors.push("missing failed terminal result after trap".into());
                }
            }
            Expectation::Incomplete => {
                if !actual.iter().any(|r| field(r, "status", "incomplete")) {
                    errors.push("missing incomplete result".into());
                }
            }
            Expectation::Failed => {
                // main returning Err is an execution failure with exit 1.
                let returned_error = fixture.mode == "run"
                    && actual.iter().any(|event| {
                        field(event, "kind", "error")
                            && event
                                .get("message")
                                .and_then(Json::as_str)
                                .is_some_and(|message| message.starts_with("main returned Err:"))
                    });
                if !actual.iter().any(|r| {
                    field(r, "kind", &fixture.mode)
                        && (field(r, "status", "failed")
                            || (returned_error && field(r, "status", "error")))
                }) {
                    errors.push("missing failed terminal result".into());
                }
            }
            Expectation::Error(..) => unreachable!(),
        }
    }
    errors
}

fn expected_exit(fixture: &Fixture) -> i32 {
    match (&fixture.expect[0], fixture.mode.as_str()) {
        (Expectation::Ok, _) => 0,
        (Expectation::Trap(_), "run") => 101,
        (Expectation::Incomplete, "run") => 102,
        (Expectation::Error(..), "run") => 2,
        _ => 1,
    }
}

fn validate_golden(fixture: &Fixture) -> Result<(), String> {
    if fixture.mode == "check" {
        return Ok(());
    }
    let expected = golden(fixture)?;
    let exit = expected_exit(fixture);
    let errors = expectation_errors(fixture, exit, &expected);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "golden disagrees with expect header: {}",
            errors.join("; ")
        ))
    }
}

#[derive(Debug, Default)]
pub struct Report {
    pub passed: usize,
    pub unverified: usize,
    pub failures: Vec<String>,
    pub unverified_mismatches: Vec<String>,
}
// Each fixture gets a records channel separate from application bytes and human diagnostics.
struct RecordsChannel(PathBuf);
impl RecordsChannel {
    fn new() -> Result<Self, String> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "laser-conformance-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e.to_string()),
            }
        }
    }
}
impl Drop for RecordsChannel {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
pub fn run_directory(binary: &Path, root: &Path) -> Result<Report, String> {
    let binary = binary.canonicalize().map_err(|e| e.to_string())?;
    run_directory_with(root, |fixture| {
        let mut command = Command::new(&binary);
        command
            .current_dir(
                fixture
                    .path
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new(".")),
            )
            .arg(&fixture.mode)
            .arg(fixture.path.file_name().unwrap());
        if fixture.ghost {
            command.arg("--ghost");
        }
        let channel = if fixture.mode == "run" {
            Some(RecordsChannel::new()?)
        } else {
            None
        };
        if let Some(channel) = &channel {
            command
                .arg("--records")
                .arg(channel.0.join("records.jsonl"));
        }
        let result = command.output().map_err(|e| e.to_string())?;
        let (records, stdout) = if fixture.mode == "run" {
            (
                fs::read(channel.as_ref().unwrap().0.join("records.jsonl"))
                    .map_err(|e| e.to_string())?,
                result.stdout,
            )
        } else {
            (result.stdout, Vec::new())
        };
        let records = String::from_utf8(records).map_err(|e| e.to_string())?;
        Ok((result.status.code().unwrap_or(-1), records, stdout))
    })
}
pub fn run_directory_with(
    root: &Path,
    mut execute: impl FnMut(&Fixture) -> Result<(i32, String, Vec<u8>), String>,
) -> Result<Report, String> {
    let fixtures = discover(root)?;
    if fixtures.is_empty() {
        return Err(format!("{}: no conformance fixtures found", root.display()));
    }
    let mut report = Report::default();
    for fixture in fixtures {
        if fixture.unverified {
            report.unverified += 1;
        }
        if let Err(e) = validate_golden(&fixture) {
            report
                .failures
                .push(format!("{}: {e}", fixture.path.display()));
        }
        match execute(&fixture).and_then(|(exit, records, stdout)| {
            let errors = [
                compare(&fixture, exit, &records),
                compare_stdout(&fixture, &stdout),
            ]
            .into_iter()
            .filter_map(Result::err)
            .collect::<Vec<_>>();
            if !errors.is_empty() {
                return Err(errors.join("\n"));
            }
            if fixture.area == "determinism" {
                let replay = execute(&fixture)?;
                if replay != (exit, records, stdout) {
                    return Err("deterministic replay differed byte-for-byte".into());
                }
            }
            Ok(())
        }) {
            Ok(()) if !fixture.unverified => report.passed += 1,
            Ok(()) => {}
            Err(e) => {
                let mismatches = if fixture.unverified {
                    &mut report.unverified_mismatches
                } else {
                    &mut report.failures
                };
                mismatches.push(format!("{}: {e}", fixture.path.display()));
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_expectation_requires_exit_one_and_the_failed_terminal_record() {
        for mode in ["run", "test"] {
            let fixture = parse_fixture(
                "orphan.lsr".into(),
                Path::new("."),
                &format!("//! mode: {mode}\n//! expect: failed\n//! note: census failure\n"),
            )
            .unwrap();
            let terminal = |status| {
                Json::parse(&format!(r#"{{"kind":"{mode}","status":"{status}"}}"#)).unwrap()
            };
            assert!(expectation_errors(&fixture, 1, &[terminal("failed")]).is_empty());
            assert!(!expectation_errors(&fixture, 0, &[terminal("failed")]).is_empty());
            for status in ["ok", "passed", "trap", "error", "incomplete"] {
                assert!(!expectation_errors(&fixture, 1, &[terminal(status)]).is_empty());
            }
            if mode == "run" {
                let returned =
                    Json::parse(r#"{"kind":"error","message":"main returned Err: 1"}"#).unwrap();
                assert!(
                    expectation_errors(&fixture, 1, &[returned.clone(), terminal("error")])
                        .is_empty()
                );
                assert!(
                    !expectation_errors(&fixture, 2, &[returned, terminal("error")]).is_empty()
                );
            }
            let census_only = Json::parse(r#"{"kind":"retention","status":"failed"}"#).unwrap();
            assert!(!expectation_errors(&fixture, 1, &[census_only]).is_empty());
            assert_eq!(expect_text(&fixture.expect[0]), "failed");
        }
    }

    #[test]
    fn normalization_erases_only_volatile_fields_and_ignores_key_order() {
        let a = Json::parse(r#"{"revision":"x","elapsed_ms":9,"nested":{"revision":"app","x":1,"elapsed_ms":50},"status":"ok"}"#).unwrap();
        let b = Json::parse(r#"{"status":"ok","nested":{"elapsed_ms":50,"x":1,"revision":"app"}}"#)
            .unwrap();
        assert_eq!(normalize(&a), normalize(&b));
        for field in ["revision", "elapsed_ms"] {
            let mut changed = b.clone();
            let mut nested = changed.get("nested").unwrap().clone();
            nested.set(field, "different");
            changed.set("nested", nested);
            assert_ne!(normalize(&a), normalize(&changed));
        }
    }
    #[test]
    fn repeated_diagnostics_are_a_multiset_and_positions_matter() {
        let text = "//! mode: check\n//! expect: error E_TYPE_MISMATCH\n//! expect: error E_TYPE_MISMATCH@4:2\n//! note: synthetic\n";
        let fixture = parse_fixture("x.lsr".into(), Path::new("."), text).unwrap();
        let d = r#"{"kind":"diagnostic","severity":"error","code":"E_TYPE_MISMATCH","span":{"start":[4,2]}}"#;
        let other = d.replace("[4,2]", "[7,1]");
        assert!(compare(&fixture, 1, &format!("{d}\n{other}\n")).is_ok());
        assert!(compare(&fixture, 1, &format!("{other}\n{d}\n")).is_ok());
        assert!(compare(&fixture, 1, d).is_err());
    }
}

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

/// Builds the package, reporting diagnostics and the build record. `None`
/// means the build did not produce a binary and the reason was reported.
fn compile(
    c: &Compilation,
    emitter: Emitter,
    mode: Mode,
    out_dir: Option<&str>,
    out: &mut Output<'_>,
) -> Result<Option<Built>, String> {
    c.diagnostics(out);
    let Some(tables) = c.tables.as_ref().filter(|_| c.errors() == 0) else {
        return Ok(None);
    };
    let dir = match out_dir {
        Some(d) => Path::new(d).to_path_buf(),
        None => std::env::temp_dir()
            .join("laser-native")
            .join(c.inputs.revision.trim_start_matches("sha256:").get(..16).unwrap_or("program")),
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
            let size = std::fs::metadata(&built.binary).map(|m| m.len()).unwrap_or(0);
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
    // A package without `main` builds its test binary instead.
    let mode = if c.tables.as_ref().is_some_and(has_main) { Mode::Main } else { Mode::Tests };
    let built = compile(&c, emitter, mode, out_dir, out)?;
    let mut r = record("summary", &c.inputs.revision);
    r.set("command", "build");
    r.set("errors", c.errors() as i64);
    r.set("elapsed_ms", started.elapsed().as_millis() as i64);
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
    for (index, name) in built.tests.iter().enumerate() {
        if filter.is_some_and(|f| !name.contains(f)) {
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

fn has_main(tables: &laser_sema::Tables) -> bool {
    tables.main.is_some()
        || tables
            .defs
            .iter()
            .any(|d| d.name == "main" && d.kind == laser_sema::tables::DefKind::Fn && d.span.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(label: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("laser-cli-native-{label}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("package.json"), r#"{"name":"t","laser":{"edition":"2026","profile":"systems"}}"#).unwrap();
        for (name, text) in files {
            std::fs::write(dir.join(name), text).unwrap();
        }
        dir
    }

    fn native(c: &Compilation, emitter: Emitter, mode: Mode, label: &str) -> Built {
        let dir = std::env::temp_dir().join(format!("laser-cli-native-out-{label}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        match laser_native::build(&c.files, c.tables.as_ref().unwrap(), emitter, mode, &dir) {
            Ok(b) => b,
            Err(BuildError::Unsupported(u)) => panic!("{u:?}"),
            Err(BuildError::Toolchain(t)) => panic!("{t}"),
        }
    }

    const FAULTS: &str = "fn add(a: i53, b: i53) -> i53 { a + b }\ntest \"ok\" { assert add(1, 2) == 3 }\ntest \"no\" { assert add(1, 2) == 4 }\ntest \"trap\" { let big: i53 = 9007199254740991\n    assert add(big, 1) > 0 }\n";

    const RECORDS: &str = r#"
value type Point = { x: i53, y: i53 }
value type Named = { name: string, at: Point, tags: List<string> }
enum Shape { Dot(Point), Box { lo: Point, hi: Point }, Empty }
fn area(s: Shape) -> i53 {
  match s {
    Shape.Box { lo, hi } => (hi.x - lo.x) * (hi.y - lo.y),
    Shape.Dot(_) => 0,
    Shape.Empty => 0,
  }
}
fn make(n: i53) -> Named {
  Named { tags: ["a", "b"], at: Point { y: n + 1, x: n }, name: "pt" }
}
fn shift(inout p: Point, by: i53) {
  p.x = p.x + by
  p.y += by
}
test "construct and read" {
  let n = make(5)
  assert n.at.x == 5 && n.at.y == 6 && n.name == "pt" && n.tags.len() == 2
  assert make(7).at.y == 8
}
test "update, mutate, compare" {
  let p = Point { x: 1, y: 2 }
  let q = { ..p, y: 9 }
  assert q == Point { x: 1, y: 9 } && p != q
  let mut m = make(1)
  m.at.x = 40
  m.tags.push("c")
  shift(m.at, 2)
  assert m.at == Point { x: 42, y: 4 } && m.tags.len() == 3
}
test "patterns" {
  let Point { x, y } = Point { x: 3, y: 4 }
  assert x + y == 7
  assert area(Shape.Box { hi: Point { x: 4, y: 5 }, lo: Point { x: 1, y: 1 } }) == 12
  match make(2) {
    Named { name, at: Point { x: 2, .. }, .. } => { assert name == "pt" },
    _ => { assert false },
  }
}
test "a trap inside a field initializer" {
  let big = Point { x: 9007199254740991, y: 0 }
  let q = { ..big, x: big.x + 1 }
  assert q.x > 0
}
"#;

    const METHODS: &str = r#"
value type Stack = { items: List<i53>, pushes: i53 }

impl Stack {
  fn new() -> Stack { Stack { items: List.empty(), pushes: 0 } }
  fn push(inout self, x: i53) {
    self.items.push(x)
    self.pushes += 1
  }
  fn len(self) -> size { self.items.len() }
  fn top(self) -> Option<i53> {
    if self.items.len() == 0 { None } else { Some(self.items[self.items.len() - 1]) }
  }
  fn sum(self) -> i53 {
    let mut t = 0
    for x in self.items { t += x }
    t
  }
}

value type Pair = { a: Stack, b: Stack }
impl Pair {
  fn len(self) -> size { self.a.len() + self.b.len() }
}

test "methods" {
  let mut s = Stack.new()
  s.push(3)
  s.push(4)
  assert s.len() == 2
  assert s.top() == Some(4)
  assert s.sum() == 7
  assert s.pushes == 2
  let p = Pair { a: s, b: Stack.new() }
  assert p.len() == 2
  assert Stack.new().len() == 0
}

test "method trap" {
  let mut s = Stack.new()
  s.push(9007199254740991)
  s.push(1)
  assert s.sum() > 0
}
"#;

    /// Status and failure code per test, the part both executors must agree on.
    fn verdicts(pairs: impl Iterator<Item = (String, String, Option<String>)>) -> Vec<String> {
        let mut out: Vec<_> = pairs
            .map(|(name, status, code)| format!("{name}: {status} {}", code.unwrap_or_default()))
            .collect();
        out.sort();
        out
    }

    // Pilot is the reference executor: native verdicts must equal its.
    #[test]
    fn native_test_verdicts_equal_pilot() {
        let faults = package("faults", &[("f.lsr", FAULTS)]);
        let records = package("records", &[("r.lsr", RECORDS)]);
        let methods = package("methods", &[("m.lsr", METHODS)]);
        let key_encoder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/key_encoder");
        for (dir, label) in [
            (key_encoder, "ke"),
            (faults, "faults"),
            (records, "records"),
            (methods, "methods"),
        ] {
            let c = load(dir.to_str().unwrap()).unwrap();
            assert_eq!(c.errors(), 0, "{label}");
            let pilot = verdicts(crate::test_support::reports(&c, None, None).into_iter().map(|r| {
                let code = r.message.as_deref().and_then(|m| m.split(':').next()).map(str::to_string);
                (r.name, r.status, code.filter(|c| c.starts_with("E_")))
            }));
            for emitter in [Emitter::C, Emitter::Rust] {
                let built = native(&c, emitter, Mode::Tests, &format!("{label}-{}", emitter.name()));
                let got = verdicts(built.tests.iter().enumerate().map(|(i, name)| {
                    let o = laser_native::run_test(&built.binary, i);
                    (name.clone(), o.status, o.code)
                }));
                assert_eq!(got, pilot, "{label} {}", emitter.name());
            }
        }
    }

    // A standalone executable prints exactly what `laser run` prints.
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
            assert_eq!(String::from_utf8_lossy(&output.stdout), pilot.stdout, "{}", emitter.name());
        }
    }
}

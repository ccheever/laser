//! @ref LLP 0043.026.000#explicit-entries — test every named file, never
//! infer enrollment from imports or the reachability of a function call.
mod native;

use crate::{elaborate_input, file_has_imports, jstr, load_module, project, target::Target};
use laser_ir::{IrModule, ScalarTy, Ty, load_program_from_disk_with_std};
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

struct Options<'a> {
    files: Vec<&'a str>,
    std_dir: Option<&'a Path>,
    fuel: u64,
    timeout: Duration,
    target: Target,
}

fn options(args: &[String], target: Target) -> Result<Options<'_>, String> {
    let mut files = Vec::new();
    let mut seen = BTreeSet::new();
    let mut unresolved = BTreeSet::new();
    let mut std_dir = None;
    let mut fuel = None;
    let mut timeout = None;
    let mut words = args.iter().map(String::as_str);
    while let Some(arg) = words.next() {
        if !arg.starts_with('-') {
            // Canonicalization can fail for an individual input. Retain its
            // spelling and diagnose the read in order with other entries.
            let first = match Path::new(arg).canonicalize() {
                Ok(identity) => seen.insert(identity),
                Err(_) => unresolved.insert(arg),
            };
            if !first {
                return Err(format!("duplicate test path: {arg}"));
            }
            files.push(arg);
            continue;
        }
        let (key, value) = arg
            .split_once('=')
            .map_or((arg, None), |(k, v)| (k, Some(v)));
        let mut read = || {
            value
                .or_else(|| words.next())
                .filter(|s| !s.is_empty() && !s.starts_with('-'))
                .ok_or_else(|| format!("{key} requires a value"))
        };
        match key {
            "--json" if value.is_none() => (),
            "--target" => {
                read()?;
            } // Validated centrally by Target::parse.
            "--std-dir" if std_dir.is_none() => std_dir = Some(Path::new(read()?)),
            "--pilot-fuel" | "--native-timeout-ms" => {
                let slot = if key == "--pilot-fuel" {
                    &mut fuel
                } else {
                    &mut timeout
                };
                let n = read()?;
                let n = n
                    .parse::<u64>()
                    .ok()
                    .filter(|&v| v > 0 && n.bytes().all(|b| b.is_ascii_digit()))
                    .ok_or_else(|| format!("{key} needs a positive integer"))?;
                if slot.replace(n).is_some() {
                    return Err(format!("specify {key} only once"));
                }
            }
            _ => return Err(format!("unexpected test option: {arg}")),
        }
    }
    if files.is_empty() {
        return Err("usage: laser test <file.lsr|file.lsrk>... [--json]".into());
    }
    Ok(Options {
        files,
        std_dir,
        target,
        fuel: fuel.unwrap_or(5_000_000),
        timeout: Duration::from_millis(timeout.unwrap_or(300_000)),
    })
}

fn load(path: &str, opts: &Options) -> Result<(Vec<IrModule>, usize), String> {
    let p = Path::new(path);
    if !p.is_file() {
        return Err(format!("expected an existing source file: {path}"));
    }
    if !matches!(p.extension().and_then(|s| s.to_str()), Some("lsrk" | "lsr")) {
        return Err(format!("expected .lsrk or .lsr: {path}"));
    }
    // @ref LLP 0041.004#one-decision-before-verification — graphs
    // must stay portable. A target flag cannot authorize imported usize.
    if file_has_imports(p) {
        let prog = load_program_from_disk_with_std(p, opts.std_dir)?;
        if prog.has_errors() {
            let mut errors = prog
                .diagnostics
                .iter()
                .map(|d| format!("[{}] {}", d.code, d.message))
                .collect::<Vec<_>>();
            for m in &prog.modules {
                errors.extend(
                    m.diagnostics
                        .iter()
                        .map(|d| project::diagnostic(&prog, &m.name, d)),
                );
            }
            return Err(errors.join("\n"));
        }
        let stem = p.file_stem().and_then(|n| n.to_str()).unwrap_or_default();
        let idx = prog
            .modules
            .iter()
            .position(|m| m.name == stem)
            .ok_or_else(|| format!("entry module `{stem}` not found"))?;
        Ok((prog.modules, idx))
    } else {
        let (name, src) = load_module(path)?;
        let m = elaborate_input(path, &name, &src, opts.target);
        if m.has_errors() {
            return Err(m
                .diagnostics
                .iter()
                .map(|d| format!("[{}] {}", d.code, d.message))
                .collect::<Vec<_>>()
                .join("\n"));
        }
        Ok((vec![m], 0))
    }
}

struct Case {
    name: String,
    ty: Ty,
    status: &'static str,
}

#[derive(Default)]
struct Entry {
    tests: Vec<Case>,
    imports: Vec<String>,
    width: String,
    started: bool,
    exhausted: usize,
}

#[derive(Default)]
struct Summary {
    passed: usize,
    failed: usize,
    errors: usize,
    exhausted: usize,
    failures: Vec<String>,
    entries: Vec<String>,
}

fn compare(
    path: &str,
    opts: &Options,
    entry: &mut Entry,
    total: &mut Summary,
    json: bool,
) -> Result<(), String> {
    let (mut modules, root) = load(path, opts)?;
    for m in &mut modules {
        // Test runs retain residual checks. This is not a certify verdict.
        laser_verify::verify_module(m);
        if m.has_errors() {
            return Err(m
                .diagnostics
                .iter()
                .map(|d| format!("[{}] {}", d.code, d.message))
                .collect::<Vec<_>>()
                .join("\n"));
        }
    }
    let m = &modules[root];
    entry.width = crate::target::label(m, json);
    for f in m
        .imported_fns
        .iter()
        .filter(|f| f.name.starts_with("test_"))
    {
        entry.imports.push(format!("{}::{}", f.module, f.name));
    }
    let mut issues = Vec::new();
    for f in m.functions.iter().filter(|f| f.name.starts_with("test_")) {
        entry.tests.push(Case {
            name: f.name.clone(),
            ty: f.ret_ty,
            status: "not_run",
        });
        if !f.params.is_empty() {
            issues.push(format!("{}: tests must take no parameters", f.name));
        }
        if native::result_type(f.ret_ty).is_none() {
            issues.push(format!(
                "{}: expected a bool or integer test result",
                f.name
            ));
        }
    }
    if entry.tests.is_empty() {
        return Err("no zero-arg `test_*` functions found".into());
    }
    if !issues.is_empty() {
        return Err(issues.join("\n"));
    }

    entry.started = true;
    // @ref LLP 0041#pilot-test-costs — state and allowance start over
    // for every case, even when two roots share a dependency.
    let mut answers = Vec::with_capacity(entry.tests.len());
    for test in &mut entry.tests {
        test.status = "invalidated";
        let mut pilot = if modules.len() > 1 {
            PilotState::new_program(m, &modules, opts.fuel)
        } else {
            PilotState::new(m, opts.fuel)
        };
        let out = pilot.eval_fn(&test.name, &mut []);
        if matches!(out, ExecOutcome::Trap(PilotTrap::FuelExhausted)) {
            entry.exhausted += 1;
        }
        answers.push(match out {
            ExecOutcome::Return(Val::Bool(b)) => Ok(i128::from(b)),
            ExecOutcome::Return(Val::Int(n)) => Ok(n),
            other => Err(format!("{other:?}")),
        });
    }

    let (fast, checked) = native::run(&modules, root, &entry.tests, opts.timeout)?;
    for (i, (test, pilot)) in entry.tests.iter_mut().zip(answers).enumerate() {
        let name = &test.name;
        let want = i128::from(test.ty.representation() == Ty::Scalar(ScalarTy::Bool));
        let line = format!("{name} 0 {want}");
        if pilot == Ok(want) && fast[i] == line && checked[i] == line {
            test.status = "passed";
            total.passed += 1;
        } else {
            test.status = "failed";
            total.failed += 1;
            if json {
                total.failures.push(format!(
                    r#"{{"test":{},"path":{},"pilot":{},"native-o3":{},"native-asan-ubsan":{},"o3_success":true,"checked_success":true}}"#,
                    jstr(name), jstr(path), jstr(&format!("{pilot:?}")), jstr(&fast[i]), jstr(&checked[i])
                ));
            } else {
                println!(
                    "  FAIL {name}: pilot={pilot:?} arm1=`{}` arm2=`{}` ({path})",
                    fast[i], checked[i]
                );
            }
        }
    }
    Ok(())
}

impl Entry {
    fn report(&self, path: &str, error: Option<&str>) -> String {
        let status = match error {
            None => "complete",
            Some(_) if self.started => "invalidated",
            Some(_) => "rejected",
        };
        let tests = self
            .tests
            .iter()
            .map(|t| format!(r#"{{"name":{},"status":"{}"}}"#, jstr(&t.name), t.status))
            .collect::<Vec<_>>()
            .join(",");
        let imports = self
            .imports
            .iter()
            .map(|s| jstr(s))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            r#"{{"path":{},"status":"{status}","tests":[{tests}],"imported_tests":[{imports}],"fuel_exhausted":{},"error":{}{}}}"#,
            jstr(path),
            self.exhausted,
            error.map_or_else(|| "null".into(), jstr),
            self.width
        )
    }
}

pub(super) fn run(args: &[String], json: bool, target: Target) -> i32 {
    let opts = match options(args, target) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let start = Instant::now();
    let mut summary = Summary::default();
    let mut width = String::new();
    for &path in &opts.files {
        let begin = Instant::now();
        let mut entry = Entry::default();
        let error = compare(path, &opts, &mut entry, &mut summary, json).err();
        summary.errors += usize::from(error.is_some());
        summary.exhausted += entry.exhausted;
        if json {
            summary.entries.push(entry.report(path, error.as_deref()));
            if opts.files.len() == 1 {
                width = entry.width;
            }
        } else {
            if !entry.imports.is_empty() {
                println!(
                    "  {path}: imported functions excluded from discovery: {}",
                    entry.imports.join(", ")
                );
            }
            if let Some(msg) = error {
                eprintln!("{path}: {msg}");
            } else {
                let passed = entry.tests.iter().filter(|t| t.status == "passed").count();
                println!(
                    "3-arm parity test {path}: {passed}/{} passed (Native -O3 == ASan/UBSan == Pilot) in {:.2} ms",
                    entry.tests.len(),
                    begin.elapsed().as_secs_f64() * 1000.0
                );
            }
        }
    }
    let ok = summary.failed == 0 && summary.errors == 0;
    if json {
        println!(
            r#"{{"ok":{ok},"passed":{},"failed":{},"pilot_fuel":{},"fuel_exhausted":{},"arms":["native-o3","native-asan-ubsan","pilot"],"failures":[{}],"elapsed_ms":{:.3}{width},"test_report_version":2,"entry_errors":{},"entries":[{}]}}"#,
            summary.passed,
            summary.failed,
            opts.fuel,
            summary.exhausted,
            summary.failures.join(","),
            start.elapsed().as_secs_f64() * 1000.0,
            summary.errors,
            summary.entries.join(",")
        );
    } else if summary.exhausted != 0 {
        println!(
            "  {} test(s) exhausted {} Pilot steps. Raise --pilot-fuel <steps> to rerun.",
            summary.exhausted, opts.fuel
        );
    }
    i32::from(!ok)
}

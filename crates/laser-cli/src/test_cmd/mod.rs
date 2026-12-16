//! @ref LLP 0043.026.000#explicit-entries — test every named file, never
//! infer enrollment from imports or the reachability of a function call.
mod native;
pub(crate) use native::region::test_region;

use crate::{elaborate_input, file_has_imports, jstr, load_module, project, target::Target};
use laser_ir::{IrModule, ScalarTy, Ty, load_program_from_disk_with_std};
use laser_pilot::{ExecOutcome, PilotState, PilotTrap, Val};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

// @ref LLP 0043.026.002#selection — default comparison or one explicit run.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arm {
    Pilot,
    Native(native::Build),
}

impl Arm {
    fn parse(value: &str) -> Result<Self, String> {
        match value {
            "pilot" => Ok(Self::Pilot),
            "native-o3" => Ok(Self::Native(native::Build::Optimized)),
            "native-asan-ubsan" => Ok(Self::Native(native::Build::Checked)),
            _ => Err(format!(
                "unknown test arm {value:?}. Expected pilot, native-o3 or native-asan-ubsan"
            )),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Pilot => "pilot",
            Self::Native(build) => build.name(),
        }
    }
}

struct Options<'a> {
    arm: Option<Arm>,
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
    let mut arm = None;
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
            "--arm" => {
                if arm.is_some() {
                    return Err("specify --arm only once".into());
                }
                arm = Some(Arm::parse(read()?)?);
            }
            "--target" => {
                read()?;
            } // Validated centrally by Target::parse.
            "--std-dir" if std_dir.is_none() => std_dir = Some(Path::new(read()?)),
            "--std-dir" => return Err("specify --std-dir only once".into()),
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
        return Err("usage: laser test <file.lsr|file.lsrk>... [--arm pilot|native-o3|native-asan-ubsan] [--json]".into());
    }
    match arm {
        Some(Arm::Pilot) if timeout.is_some() => {
            return Err("--native-timeout-ms requires a native arm".into());
        }
        Some(Arm::Native(_)) if fuel.is_some() => return Err("--pilot-fuel requires Pilot".into()),
        _ => (),
    }
    Ok(Options {
        arm,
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
    for test in &mut entry.tests {
        test.status = "invalidated";
    }
    let compare_all = [
        Arm::Pilot,
        Arm::Native(native::Build::Optimized),
        Arm::Native(native::Build::Checked),
    ];
    let selected = opts
        .arm
        .as_ref()
        .map_or(compare_all.as_slice(), std::slice::from_ref);
    let mut batches = Vec::with_capacity(selected.len());
    for &arm in selected {
        let batch = match arm {
            Arm::Pilot => Batch::Pilot(run_pilot(m, &modules, entry, opts)?),
            Arm::Native(build) => Batch::Native(native::run(
                &modules,
                root,
                &entry.tests,
                opts.timeout,
                build,
            )?),
        };
        batches.push((arm, batch));
    }

    // No totals are recorded until every requested batch is valid.
    for (i, test) in entry.tests.iter_mut().enumerate() {
        let name = &test.name;
        let want = i128::from(test.ty.representation() == Ty::Scalar(ScalarTy::Bool));
        if batches.iter().all(|(_, batch)| batch.passed(i, name, want)) {
            test.status = "passed";
            total.passed += 1;
            continue;
        }
        test.status = "failed";
        total.failed += 1;
        if json {
            let mut fields = format!(r#""test":{},"path":{}"#, jstr(name), jstr(path));
            fields.push_str(&answers(&batches, i, opts.arm.is_none()));
            total.failures.push(format!("{{{fields}}}"));
        } else if let Some(arm) = opts.arm {
            println!(
                "  FAIL {name}: {}={} ({path})",
                arm.name(),
                batches[0].1.answer(i)
            );
        } else {
            println!(
                "  FAIL {name}: pilot={} arm1=`{}` arm2=`{}` ({path})",
                batches[0].1.answer(i),
                batches[1].1.answer(i),
                batches[2].1.answer(i)
            );
        }
    }
    Ok(())
}

enum Batch {
    Pilot(Vec<Result<i128, String>>),
    Native(Vec<native::Row>),
}

// @ref LLP 0043.044.003#native-failure-rows — preserve the validated
// rows and the field order for successful returns. Only traps and user
// failures add an explanation. Completing a batch is a separate fact.
fn answers(batches: &[(Arm, Batch)], i: usize, comparison: bool) -> String {
    let mut fields = String::new();
    let mut flags = String::new();
    let mut labels = String::new();
    for (arm, batch) in batches {
        let name = arm.name();
        let raw = match batch {
            Batch::Pilot(_) => batch.answer(i),
            Batch::Native(rows) => {
                let row = &rows[i];
                if comparison {
                    let key = match arm {
                        Arm::Native(native::Build::Optimized) => "o3_success",
                        Arm::Native(native::Build::Checked) => "checked_success",
                        Arm::Pilot => unreachable!("native batch"),
                    };
                    flags.push_str(&format!(r#","{key}":{}"#, row.status == 0));
                }
                if let Some(reason) = row.failure() {
                    labels.push_str(&format!(r#","{name}_status":{}"#, jstr(&reason)));
                }
                row.raw.clone()
            }
        };
        fields.push_str(&format!(r#","{name}":{}"#, jstr(&raw)));
    }
    fields + &flags + &labels
}

#[test]
fn native_return_flags_follow_the_individual_row() {
    let batch = |build, status| {
        let raw = format!("test_x {status} 0");
        (Arm::Native(build), Batch::Native(vec![native::Row { raw, status }]))
    };
    let mixed = [batch(native::Build::Checked, 0), batch(native::Build::Optimized, 1)];
    let fields = answers(&mixed, 0, true);
    assert!(fields.contains(r#""o3_success":false"#));
    assert!(fields.contains(r#""checked_success":true"#));
    assert!(!fields.contains("native-asan-ubsan_status"));
    assert!(mixed[1].1.answer(0).contains("LASER_TRAP_BOUNDS, no result"));
    for (status, message) in [(9, "LASER_FAIL + 3"), (99, "LASER_TRAP_UNSOUND_DELETION or LASER_FAIL + 93")] {
        assert!(batch(native::Build::Checked, status).1.answer(0).contains(message));
    }
}

impl Batch {
    fn passed(&self, i: usize, name: &str, want: i128) -> bool {
        match self {
            Self::Pilot(values) => values[i] == Ok(want),
            Self::Native(lines) => lines[i].raw == format!("{name} 0 {want}"),
        }
    }
    fn answer(&self, i: usize) -> String {
        match self {
            Self::Pilot(values) => format!("{:?}", values[i]),
            Self::Native(rows) => {
                let row = &rows[i];
                match row.failure() {
                    Some(reason) => format!("{} ({reason}, no result)", row.raw),
                    None => row.raw.clone(),
                }
            }
        }
    }
}

fn run_pilot(
    m: &IrModule,
    modules: &[IrModule],
    entry: &mut Entry,
    opts: &Options,
) -> Result<Vec<Result<i128, String>>, String> {
    // @ref LLP 0041#pilot-test-costs — state and allowance start over
    // for every case, even when two roots share a dependency.
    let mut answers = Vec::with_capacity(entry.tests.len());
    for test in &entry.tests {
        let mut pilot = if modules.len() > 1 {
            PilotState::new_program(m, modules, opts.fuel)
        } else {
            PilotState::new(m, opts.fuel)
        };
        let out = pilot.eval_fn(&test.name, &mut []);
        if matches!(out, ExecOutcome::Trap(PilotTrap::FuelExhausted)) {
            entry.exhausted += 1;
        }
        validate_pilot(test.ty, &out).map_err(|e| format!("pilot: {}: {e}", test.name))?;
        answers.push(match out {
            ExecOutcome::Return(Val::Bool(b)) => Ok(i128::from(b)),
            ExecOutcome::Return(Val::Int(n)) => Ok(n),
            other => Err(format!("{other:?}")),
        });
    }
    Ok(answers)
}

// Preserve the returned kind until after checking it. An interpreter
// limitation invalidates a batch just as a missing native row does.
fn validate_pilot(ty: Ty, out: &ExecOutcome) -> Result<(), String> {
    use ExecOutcome::{Fail, Return, Trap};
    match out {
        Return(Val::Bool(_)) if ty.representation() == Ty::Scalar(ScalarTy::Bool) => Ok(()),
        Return(Val::Int(n))
            if matches!(ty.representation(),Ty::Scalar(sc)
            if sc.is_int() && sc.bounds().is_some_and(|(lo,hi)| (lo..=hi).contains(n))) =>
        {
            Ok(())
        }
        Fail(_)
        | Trap(
            PilotTrap::Bounds { .. }
            | PilotTrap::Overflow { .. }
            | PilotTrap::DivByZero
            | PilotTrap::ContractViolation { .. }
            | PilotTrap::FuelExhausted,
        ) => Ok(()),
        Trap(PilotTrap::Unsupported(msg)) => Err(format!("unsupported operation: {msg}")),
        Return(_) => Err(format!("invalid result for {ty:?}: {out:?}")),
    }
}

impl Entry {
    fn report(&self, path: &str, error: Option<&str>, arm: Option<Arm>) -> String {
        let status = match error {
            None if arm.is_some() && self.exhausted != 0 => "exhausted",
            None => "complete",
            Some(_) if self.started => "invalidated",
            Some(_) => "rejected",
        };
        let coverage = arm.map_or_else(String::new, |arm| {
            let name = jstr(arm.name());
            let attempted = if self.started { &name } else { "" };
            let completed = if status == "complete" { &name } else { "" };
            format!(r#","attempted_arms":[{attempted}],"completed_arms":[{completed}]"#)
        });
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
            r#"{{"path":{},"status":"{status}","tests":[{tests}],"imported_tests":[{imports}],"fuel_exhausted":{},"error":{}{}{coverage}}}"#,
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
        if !json && let Some(arm) = opts.arm {
            println!("{} test {path}", arm.name());
        }
        let error = compare(path, &opts, &mut entry, &mut summary, json).err();
        // @ref LLP 0043.026.002#final-trial-contract — fuel is an
        // incomplete selection, even when other tests have failed.
        summary.errors +=
            usize::from(error.is_some() || (opts.arm.is_some() && entry.exhausted != 0));
        summary.exhausted += entry.exhausted;
        if json {
            summary
                .entries
                .push(entry.report(path, error.as_deref(), opts.arm));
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
                if opts.arm.is_some() {
                    if entry.exhausted != 0 {
                        println!(
                            "  incomplete, {} test(s) exhausted Pilot fuel",
                            entry.exhausted
                        );
                    }
                    println!(
                        "  {passed}/{} passed in {:.2} ms",
                        entry.tests.len(),
                        begin.elapsed().as_secs_f64() * 1000.0
                    );
                } else {
                    println!(
                        "3-arm parity test {path}: {passed}/{} passed (Native -O3 == ASan/UBSan == Pilot) in {:.2} ms",
                        entry.tests.len(),
                        begin.elapsed().as_secs_f64() * 1000.0
                    );
                }
            }
        }
    }
    let ok = summary.failed == 0 && summary.errors == 0;
    if json {
        let (version, limits, coverage) = if let Some(arm) = opts.arm {
            let name = jstr(arm.name());
            let completed = if summary.errors == 0 { &name } else { "" };
            let limits = match arm {
                Arm::Pilot => format!(r#""pilot_fuel":{}"#, opts.fuel),
                Arm::Native(_) => format!(r#""native_timeout_ms":{}"#, opts.timeout.as_millis()),
            };
            (
                3,
                limits,
                format!(r#""arms":[{completed}],"requested_arm":{name},"comparison":false"#),
            )
        } else {
            (
                2,
                format!(r#""pilot_fuel":{}"#, opts.fuel),
                r#""arms":["native-o3","native-asan-ubsan","pilot"]"#.to_owned(),
            )
        };
        println!(
            r#"{{"ok":{ok},"passed":{},"failed":{},{limits},"fuel_exhausted":{},{coverage},"failures":[{}],"elapsed_ms":{:.3}{width},"test_report_version":{version},"entry_errors":{},"entries":[{}]}}"#,
            summary.passed,
            summary.failed,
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
    if opts.arm.is_some() && summary.errors != 0 {
        3
    } else {
        i32::from(!ok)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_interpreter_answers_cannot_pass_or_count_as_faults() {
        use ExecOutcome::{Return, Trap};
        let flag = Ty::Scalar(ScalarTy::Bool);
        let byte = Ty::Scalar(ScalarTy::U8);
        assert!(validate_pilot(flag, &Return(Val::Bool(true))).is_ok());
        assert!(validate_pilot(byte, &Return(Val::Int(0))).is_ok());
        assert!(validate_pilot(flag, &Return(Val::Int(1))).is_err());
        assert!(validate_pilot(byte, &Return(Val::Bool(false))).is_err());
        assert!(validate_pilot(byte, &Return(Val::Int(256))).is_err());
        assert!(validate_pilot(byte, &Trap(PilotTrap::Unsupported("example".into()))).is_err());
        assert!(validate_pilot(flag, &Trap(PilotTrap::DivByZero)).is_ok());
    }
}

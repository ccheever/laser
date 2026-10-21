use crate::{
    args::{Command, HELP},
    backend, conformance, format,
    input::Inputs,
    output::{Output, record},
    query, why,
};
use laser_core::{Diagnostic, Json, Severity, Span, diag::Diagnostics};
use laser_sema::{Tables, tables::EnforcementMode};
use laser_syntax::ast::File;
use std::{io::BufRead, path::Path, time::Instant};

pub(crate) struct Compilation {
    pub inputs: Inputs,
    pub files: Vec<File>,
    pub tables: Option<Tables>,
    pub module_paths: Vec<(laser_core::FileId, String)>,
    pub parse_diags: Diagnostics,
    pub check_diags: Diagnostics,
}
impl Compilation {
    pub fn load(paths: &[String], check: bool) -> Result<Self, String> {
        let inputs = Inputs::read(paths)?;
        Self::from_inputs(inputs, check)
    }
    pub(crate) fn from_inputs(inputs: Inputs, check: bool) -> Result<Self, String> {
        let mut parse_diags = Diagnostics::new();
        let mut files = Vec::new();
        let mut next = 0;
        for source in inputs.sources.files() {
            match backend::call("parser", || {
                laser_syntax::parse_file(source.id, &source.text, next, &mut parse_diags)
            }) {
                Ok((file, id)) => {
                    files.push(file);
                    next = id;
                }
                Err(message) => {
                    parse_diags.error("E_UNSUPPORTED", Span::new(source.id, 0, 0), message)
                }
            }
        }
        let mut check_diags = Diagnostics::new();
        let sources = inputs.sources.files();
        let canonical = &inputs.canonical_paths;
        let mut root = canonical[0].parent().unwrap_or(Path::new(""));
        while canonical.iter().any(|p| !p.starts_with(root)) {
            root = root.parent().unwrap_or(Path::new(""));
        }
        let package_root = root
            .ancestors()
            .find(|p| crate::input::laser_package(p))
            .unwrap_or(root);
        let package_root = if inputs.in_memory {
            Path::new("")
        } else {
            package_root
        };
        let module_paths = sources
            .iter()
            .zip(canonical)
            .map(|(s, path)| {
                (
                    s.id,
                    path.strip_prefix(package_root)
                        .unwrap_or(path)
                        .to_string_lossy()
                        .into_owned(),
                )
            })
            .collect::<Vec<_>>();
        let tables = if check && !files.is_empty() {
            match backend::call("semantic checker", || {
                // @ref LLP 0001.002#3-modules-packages-and-visibility — directories are modules
                laser_sema::check_package_with_paths(&files, &module_paths, &mut check_diags)
            }) {
                Ok(tables) => Some(tables),
                Err(message) => {
                    check_diags.error("E_UNSUPPORTED", files[0].span, message);
                    None
                }
            }
        } else {
            None
        };
        parse_diags.sort();
        check_diags.sort();
        Ok(Self {
            inputs,
            files,
            tables,
            module_paths,
            parse_diags,
            check_diags,
        })
    }
    pub fn errors(&self) -> usize {
        self.parse_diags.error_count() + self.check_diags.error_count()
    }
    pub fn diagnostics(&self, out: &mut Output<'_>) {
        // @ref LLP 0007#architecture — preserve phase order while recovering across files
        for d in self.parse_diags.items.iter().chain(&self.check_diags.items) {
            out.diagnostic(d, &self.inputs.sources, &self.inputs.revision);
        }
    }
    fn summary(&self, command: &str, started: Instant, out: &mut Output<'_>) {
        let mut r = record("summary", &self.inputs.revision);
        r.set("command", command);
        r.set("errors", self.errors() as i64);
        r.set(
            "warnings",
            self.parse_diags
                .items
                .iter()
                .chain(&self.check_diags.items)
                .filter(|d| d.severity == Severity::Warning)
                .count() as i64,
        );
        r.set("elapsed_ms", started.elapsed().as_millis() as i64);
        out.emit(r);
    }
    fn enforcement(&self, out: &mut Output<'_>) {
        if let Some(tables) = &self.tables {
            for e in &tables.enforcement {
                let mut r = record("enforcement", &self.inputs.revision);
                r.set("rule", e.rule);
                r.set(
                    "mode",
                    match e.mode {
                        EnforcementMode::Static => "static",
                        EnforcementMode::Dynamic => "dynamic",
                        EnforcementMode::Unsupported => "unsupported",
                    },
                );
                out.emit(r);
            }
        }
    }
}

pub(crate) fn execute(
    command: Command,
    stdin: &mut dyn BufRead,
    out: &mut Output<'_>,
) -> Result<i32, String> {
    let empty = laser_core::revision_of(&[]);
    match command {
        Command::Help => {
            let mut r = record("help", &empty);
            r.set("text", HELP);
            out.emit(r);
            Ok(0)
        }
        Command::Version => {
            let mut r = record("version", &empty);
            r.set("version", env!("CARGO_PKG_VERSION"));
            out.emit(r);
            Ok(0)
        }
        Command::Why(code) => {
            let text =
                why::lookup(&code).ok_or_else(|| format!("unknown diagnostic code `{code}`"))?;
            let mut r = record("why", &empty);
            r.set("code", code);
            r.set("text", text);
            out.emit(r);
            Ok(0)
        }
        Command::Check(paths) => {
            let started = Instant::now();
            let c = Compilation::load(&paths, true)?;
            c.diagnostics(out);
            c.enforcement(out);
            c.summary("check", started, out);
            Ok(i32::from(c.errors() != 0))
        }
        Command::CheckStubBodies(file) => {
            let started = Instant::now();
            let c = crate::stub_bodies::load(&file)?;
            c.diagnostics(out);
            c.enforcement(out);
            c.summary("check", started, out);
            Ok(i32::from(c.errors() != 0))
        }
        Command::Run(path, target, _) => run_program(&path, &target, out),
        Command::Test(path, filter) => test_program(&path, filter.as_deref(), out),
        Command::Fmt(paths, check) => format::execute(&paths, check, out),
        Command::Query(kind, subject, budget) => {
            query::execute_budget(&kind, &subject, budget, out)
        }
        Command::FmtPackage(path) => format::package(&path, out),
        Command::Session => crate::session::serve(stdin, out),
        Command::Fixtures(path) => {
            let default = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance");
            let root = path.as_deref().map(Path::new).unwrap_or(&default);
            let fixtures = conformance::discover(root)?;
            let mut parts = Vec::new();
            for f in &fixtures {
                parts.push(f.path.to_string_lossy().into_owned());
                parts.push(std::fs::read_to_string(&f.path).map_err(|e| e.to_string())?);
            }
            let revision =
                laser_core::revision_of(&parts.iter().map(|s| s.as_bytes()).collect::<Vec<_>>());
            for r in conformance::listing(&fixtures, &revision) {
                out.emit(r);
            }
            Ok(0)
        }
    }
}

fn run_program(path: &str, target: &str, out: &mut Output<'_>) -> Result<i32, String> {
    let c = Compilation::load(&[path.into()], true)?;
    c.diagnostics(out);
    c.enforcement(out);
    if target != "pilot" {
        let span = Span::new(c.inputs.sources.files()[0].id, 0, 0);
        out.diagnostic(
            &Diagnostic::error(
                "E_UNSUPPORTED_TARGET",
                span,
                format!("target `{target}` is unavailable; v0 supports pilot"),
            ),
            &c.inputs.sources,
            &c.inputs.revision,
        );
    }
    let mut status = "error".to_string();
    let mut stdout = String::new();
    let mut entry_error = false;
    if c.errors() == 0 && target == "pilot" {
        if let Some(tables) = &c.tables {
            let mut diags = Diagnostics::new();
            match backend::call("Pilot evaluator", || {
                laser_pilot::run_main(&c.files, tables, &mut diags)
            }) {
                Ok(report) => {
                    status = report.status;
                    if status == "error" {
                        // LANE-STUB: Pilot RunReport lacks the returned error; use its root value snapshot.
                        if let Some(value) = report
                            .trace
                            .iter()
                            .rev()
                            .find(|event| {
                                event.get("kind").and_then(Json::as_str) == Some("value")
                                    && event.get("task").and_then(Json::as_i64) == Some(0)
                            })
                            .and_then(|event| event.get("value"))
                        {
                            let mut error = record("error", &c.inputs.revision);
                            error.set(
                                "message",
                                format!("main returned Err: {}", value.to_string_compact()),
                            );
                            error.set("value", value.clone());
                            out.run_error(error);
                        }
                    }
                    for mut event in report.trace {
                        event.set("revision", c.inputs.revision.as_str());
                        out.emit(event);
                    }
                    stdout = report.stdout;
                }
                Err(message) => diags.error("E_UNSUPPORTED", c.files[0].span, message),
            }
            entry_error = status == "error" && diags.has_errors();
            diags.sort();
            for d in &diags.items {
                out.diagnostic(d, &c.inputs.sources, &c.inputs.revision);
            }
            if status == "ok" && diags.has_errors() {
                status = "error".into();
            }
        }
    }
    let mut r = record("run", &c.inputs.revision);
    r.set("status", status.as_str());
    out.emit(r);
    out.program(&stdout);
    Ok(match status.as_str() {
        "ok" => 0,
        "trap" => 101,
        "incomplete" => 102,
        "error" if c.errors() > 0 || target != "pilot" || entry_error => 2,
        _ => 1,
    })
}

fn test_program(path: &str, filter: Option<&str>, out: &mut Output<'_>) -> Result<i32, String> {
    let started = Instant::now();
    let c = Compilation::load(&[path.into()], true)?;
    c.diagnostics(out);
    c.enforcement(out);
    let mut passed = 0usize;
    let mut failed = 0usize;
    if c.tables.is_some() {
        for report in crate::test_support::reports(&c, filter, None) {
            for mut event in report.trace {
                event.set("revision", c.inputs.revision.as_str());
                out.emit(event);
            }
            if report.status == "passed" {
                passed += 1;
            } else {
                failed += 1;
            }
            let mut r = record("test", &c.inputs.revision);
            r.set("name", report.name);
            r.set("status", report.status);
            r.set(
                "message",
                report.message.map(Json::from).unwrap_or(Json::Null),
            );
            r.set(
                "span",
                report
                    .span
                    .map(|s| laser_core::diag::span_json(&c.inputs.sources, s))
                    .unwrap_or(Json::Null),
            );
            out.emit(r);
        }
    }
    let mut r = record("summary", &c.inputs.revision);
    r.set("command", "test");
    r.set("passed", passed);
    r.set("failed", failed);
    r.set("errors", c.errors());
    r.set("elapsed_ms", started.elapsed().as_millis() as i64);
    out.emit(r);
    Ok(i32::from(c.errors() != 0 || failed != 0))
}

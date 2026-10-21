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
    pub parse_diags: Diagnostics,
    pub check_diags: Diagnostics,
}
impl Compilation {
    pub fn load(paths: &[String], check: bool) -> Result<Self, String> {
        let inputs = Inputs::read(paths)?;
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
        let tables = if check && !files.is_empty() {
            match backend::call("semantic checker", || {
                // @ref LLP 0001.002#3-modules-packages-and-visibility — directories are modules
                let sources = inputs.sources.files();
                let paths = inputs
                    .paths
                    .iter()
                    .map(|p| p.canonicalize().unwrap())
                    .collect::<Vec<_>>();
                let mut root = paths[0].parent().unwrap_or(Path::new(""));
                while paths.iter().any(|p| !p.starts_with(root)) {
                    root = root.parent().unwrap_or(Path::new(""));
                }
                let package_root = root
                    .ancestors()
                    .find(|p| p.join("package.json").is_file())
                    .unwrap_or(root);
                let paths = sources
                    .iter()
                    .zip(&paths)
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
                laser_sema::check_package_with_paths(&files, &paths, &mut check_diags)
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
        Command::Run(path, target) => run_program(&path, &target, out),
        Command::Test(path, filter) => test_program(&path, filter.as_deref(), out),
        Command::Fmt(paths, check) => format::execute(&paths, check, out),
        Command::Query(kind, subject) => query::execute(&kind, &subject, out),
        Command::Session => session_stub(stdin, out),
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
    if c.errors() == 0 && target == "pilot" {
        if let Some(tables) = &c.tables {
            let mut diags = Diagnostics::new();
            match backend::call("Pilot evaluator", || {
                laser_pilot::run_main(&c.files, tables, &mut diags)
            }) {
                Ok(report) => {
                    status = report.status;
                    for mut event in report.trace {
                        event.set("revision", c.inputs.revision.as_str());
                        out.emit(event);
                    }
                    stdout = report.stdout;
                }
                Err(message) => diags.error("E_UNSUPPORTED", c.files[0].span, message),
            }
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
    if out.human && !stdout.is_empty() {
        out.raw(&stdout);
    }
    Ok(i32::from(status != "ok"))
}

fn test_program(path: &str, filter: Option<&str>, out: &mut Output<'_>) -> Result<i32, String> {
    let started = Instant::now();
    let c = Compilation::load(&[path.into()], true)?;
    c.diagnostics(out);
    c.enforcement(out);
    let mut passed = 0usize;
    let mut failed = 0usize;
    if c.errors() == 0 {
        if let Some(tables) = &c.tables {
            for report in laser_pilot::run_tests(&c.files, tables, filter) {
                for event in report.trace {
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

// LANE-STUB: replace when lane 3 exports its session. No operation advances fake state here.
fn session_stub(stdin: &mut dyn BufRead, out: &mut Output<'_>) -> Result<i32, String> {
    let revision = laser_core::revision_of(&[]);
    let mut code = 0;
    for line in stdin.lines() {
        let line = line.map_err(|e| format!("session input: {e}"))?;
        if line.trim().is_empty() {
            continue;
        }
        let request = Json::parse(&line);
        let mut r = record("error", &revision);
        match request {
            Ok(request) => {
                if let Some(id) = request.get("id") {
                    r.set("id", id.clone());
                }
                if let Some(op) = request.get("op").and_then(Json::as_str) {
                    if !matches!(
                        op,
                        "load"
                            | "eval"
                            | "test"
                            | "trace"
                            | "clock"
                            | "fakes"
                            | "schedule"
                            | "state"
                            | "step"
                            | "retention"
                            | "reset"
                    ) {
                        r.set("message", format!("unknown session operation `{op}`"));
                        out.emit(r);
                        code = 2;
                        continue;
                    }
                    r.set("kind", "enforcement");
                    r.set("rule", "pilot-session");
                    r.set("mode", "unsupported");
                    r.set("op", op);
                    r.set("status", "not_implemented");
                    r.set(
                        "message",
                        "Pilot session is not implemented (no public session entry point)",
                    );
                    code = code.max(1);
                } else {
                    r.set("message", "session request requires a string `op`");
                    code = 2;
                }
            }
            Err(e) => {
                r.set("message", format!("invalid session JSON: {e:?}"));
                code = 2;
            }
        }
        out.emit(r);
    }
    Ok(code)
}

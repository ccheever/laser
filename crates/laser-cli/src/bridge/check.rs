//! @ref LLP 0034.002#checking-mixed-programs — stop after the same frontend
//! as run and build. The TypeScript compiler emits declarations and JS into
//! scratch space. No application code runs during this check.
use super::{
    Result,
    program::{self, Action, Options, Plan, Scratch},
    schema::{self, Buffers},
    signatures,
};
use crate::{byte_offset_to_line_col, jstr};
use laser_ir::{IrModule, Severity};
use laser_syntax::compact::SourceMap;
use std::{env, error::Error, fmt, time::Instant};

#[derive(Debug)]
struct Problem {
    file: String,
    code: String,
    line: usize,
    col: usize,
    message: String,
    hint: Option<String>,
}

impl Problem {
    fn json(&self) -> String {
        format!(
            r#"{{"file":{},"code":{},"severity":"Error","line":{},"col":{},"message":{},"hint":{}}}"#,
            jstr(&self.file),
            jstr(&self.code),
            self.line,
            self.col,
            jstr(&self.message),
            self.hint
                .as_deref()
                .map(jstr)
                .unwrap_or_else(|| "null".into())
        )
    }
}

#[derive(Debug)]
struct Problems(Vec<Problem>);
impl Error for Problems {}
impl fmt::Display for Problems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, p) in self.0.iter().enumerate() {
            if i > 0 {
                writeln!(f)?
            }
            write!(f, "{}", p.file)?;
            if p.line != 0 {
                write!(f, ":{}:{}", p.line, p.col)?
            }
            write!(f, ": [{}] {}", p.code, p.message)?;
            if let Some(h) = &p.hint {
                write!(f, "\n  hint: {h}")?
            }
        }
        Ok(())
    }
}

pub(super) fn diagnose(m: &IrModule, map: &SourceMap) -> Result<()> {
    if !m.has_errors() {
        return Ok(());
    }
    let errors = m
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .map(|d| {
            let (line, col) = map
                .origin(d.span)
                .map(|o| byte_offset_to_line_col(&map.source, o.span.start))
                .unwrap_or_default();
            Problem {
                file: m.name.clone(),
                code: d.code.into(),
                line,
                col,
                message: d.message.clone(),
                hint: d.hint.clone(),
            }
        })
        .collect();
    Err(Problems(errors).into())
}

pub(super) fn in_file(name: &str, err: Box<dyn Error>) -> Box<dyn Error> {
    match err.downcast::<Problems>() {
        Ok(mut list) => {
            for p in &mut list.0 {
                p.file = name.to_owned()
            }
            list
        }
        Err(e) => {
            let text = e.to_string();
            let text = text.strip_prefix(&format!("{name}: ")).unwrap_or(&text);
            let (line, text) = text
                .strip_prefix("K line ")
                .and_then(|s| s.split_once(": "))
                .and_then(|(n, rest)| Some((n.parse().ok()?, rest)))
                .unwrap_or((0, text));
            let (code, message) = text
                .strip_prefix('[')
                .and_then(|s| s.split_once("] "))
                .filter(|(code, _)| code.starts_with("LSR"))
                .unwrap_or(("bridge", text));
            Problems(vec![Problem {
                file: name.into(),
                code: code.into(),
                line,
                col: 0,
                message: message.into(),
                hint: None,
            }])
            .into()
        }
    }
}

// A location is optional. Retain the entire compiler message for global
// errors, multiline diagnostics and unfamiliar TypeScript output.
fn ts_line(line: &str) -> Option<Problem> {
    let (loc, desc) = line.split_once("): error TS")?;
    let (file, pos) = loc.rsplit_once('(')?;
    let (line, col) = pos.split_once(',')?;
    let (code, message) = desc.split_once(": ")?;
    Some(Problem {
        file: file.into(),
        code: format!("TS{code}"),
        line: line.parse().ok()?,
        col: col.parse().ok()?,
        message: message.into(),
        hint: None,
    })
}

pub(super) fn typescript(out: &std::process::Output) -> Box<dyn Error> {
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let mut list = Vec::new();
    for line in text.lines() {
        if let Some(p) = ts_line(line) {
            list.push(p)
        } else if let Some(last) = list.last_mut() {
            last.message.push('\n');
            last.message.push_str(line);
        } else {
            return format!("TypeScript check failed\n{text}").into();
        }
    }
    if list.is_empty() {
        return format!("TypeScript check failed ({})", out.status).into();
    }
    Problems(list).into()
}

fn check(args: &[String]) -> Result<(String, String)> {
    // Plain check accepts --json on either side of the file.
    let mut reordered;
    let args = if args.first().is_some_and(|s| s == "--json") {
        reordered = args.to_owned();
        reordered.rotate_left(1);
        &reordered[..]
    } else {
        args
    };
    let options = Options::parse(args, Action::Check)?;
    let out = Scratch::new(&env::temp_dir())?;
    let entry = jstr(options.entry);
    let (fields, label) = match options.prepare(out.path())? {
        Plan::Native { checks, .. } => (
            format!(r#""ibex":false,"buffers":"none"{}"#, checks.field()),
            "standalone K".to_owned(),
        ),
        Plan::Project(project) => {
            let count = project.program.modules.len();
            let checks = project.check()?;
            (
                format!(r#""ibex":false,"buffers":"none","modules":{count}{}"#, checks.field()),
                format!("native K project, {count} modules"),
            )
        }
        Plan::Script(g) => {
            if g.mode == Buffers::Loan {
                let sdk =
                    program::sdk().ok_or("set LASER_IBEX_SDK to the Ibex3 release directory")?;
                schema::validate_loan(&schema::runtime(&sdk)?)?;
            }
            let api = &g.api;
            let label = format!(
                "{} native exports, {} script exports, {} K entries",
                api.native,
                api.scripts.len(),
                api.entries.len()
            );
            (
                format!(
                    r#""ibex":true,"buffers":"{}","api":{}"#,
                    g.mode.name(),
                    g.schema
                ),
                label,
            )
        }
    };
    Ok((format!(r#""entry":{entry},{fields}"#), label))
}

pub(crate) fn check_program(
    args: &[String],
    path: &str,
    source: Option<&str>,
    json: bool,
) -> Option<i32> {
    let explicit = args.iter().any(|a| {
        a == "--entry"
            || a.starts_with("--entry=")
            || a.starts_with("--buffers=")
            || a == "--guard-sums"
    });
    let program = path.ends_with(".ts")
        || source.is_some_and(|s| explicit || !matches!(signatures::import(s), Ok(None)));
    if !program {
        return None;
    }
    let start = Instant::now();
    let result = check(args);
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let ok = result.is_ok();
    if json {
        let detail = match result {
            Ok((info, _)) => format!(r#"{info},"diagnostics":[]"#),
            Err(e) => {
                let diagnostics = if let Some(list) = e.downcast_ref::<Problems>() {
                    list.0
                        .iter()
                        .map(Problem::json)
                        .collect::<Vec<_>>()
                        .join(",")
                } else {
                    Problem {
                        file: path.to_owned(),
                        code: "bridge".into(),
                        line: 0,
                        col: 0,
                        message: e.to_string(),
                        hint: None,
                    }
                    .json()
                };
                format!(r#""diagnostics":[{diagnostics}]"#)
            }
        };
        println!(
            r#"{{"file":{},"ok":{ok},"elapsed_ms":{ms:.3},"scope":"program_frontend",{detail}}}"#,
            jstr(path)
        );
    } else {
        match result {
            Ok((_, label)) => println!("check {path}: OK ({ms:.2} ms, {label}, frontend only)"),
            Err(e) => eprintln!("check {path}: {e}"),
        }
    }
    Some(if ok { 0 } else { 1 })
}

//! Native execution for the v0 slice: lower the checked program to the native
//! IR, print it as C or Rust, and let an existing compiler produce machine
//! code. Pilot stays the reference executor; this crate supplies the
//! deployment and performance evidence decision 37 asks for.
//! @ref LLP 0001.018#2-decisions-this-specification-fixes — decision 37, two emitters measured

mod c_types;
mod emit_c;
mod emit_rust;
pub mod fragment;
pub mod ir;
mod lower;

pub use lower::{Unsupported, lower};

use laser_sema::Tables;
use laser_syntax::ast::File;
use std::{
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emitter {
    C,
    Rust,
}

impl Emitter {
    pub fn name(self) -> &'static str {
        match self {
            Emitter::C => "c",
            Emitter::Rust => "rust",
        }
    }
}

/// What the binary runs: the package's `fn main`, or its tests one per process.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Main,
    Tests,
}

pub struct Built {
    pub binary: PathBuf,
    pub source: PathBuf,
    pub tests: Vec<String>,
    pub test_defs: Vec<laser_sema::DefId>,
    /// Phase name and wall time, in order: lower, emit, compile.
    pub phases: Vec<(&'static str, Duration)>,
}

pub enum BuildError {
    Unsupported(Vec<Unsupported>),
    Toolchain(String),
}

/// Lowers, emits, and compiles into `out_dir`, which must exist.
pub fn build(
    files: &[File],
    tables: &Tables,
    emitter: Emitter,
    mode: Mode,
    out_dir: &Path,
) -> Result<Built, BuildError> {
    let mut phases = vec![];
    let started = Instant::now();
    let selected;
    let files = if mode == Mode::Main {
        selected = lower::reachable::from_main(files, tables);
        &selected
    } else {
        files
    };
    let program = lower::lower_with_host(files, tables, mode == Mode::Main)
        .map_err(BuildError::Unsupported)?;
    if mode == Mode::Main && program.main.is_none() {
        return Err(BuildError::Toolchain(
            "the package has no fn main(caps: Caps)".into(),
        ));
    }
    phases.push(("lower", started.elapsed()));
    let main = mode == Mode::Main;
    let started = Instant::now();
    let (text, extension) = match emitter {
        Emitter::Rust => (emit_rust::emit(&program, main), "rs"),
        Emitter::C => (emit_c::emit(&program, main), "c"),
    };
    let stem = if main { "main" } else { "tests" };
    let source = out_dir.join(format!("{stem}.{extension}"));
    std::fs::write(&source, text).map_err(|e| BuildError::Toolchain(e.to_string()))?;
    phases.push(("emit", started.elapsed()));
    let binary = out_dir.join(format!("{stem}-{}", emitter.name()));
    let started = Instant::now();
    let mut command = match emitter {
        Emitter::Rust => {
            let mut c = Command::new("rustc");
            c.args(["--edition", "2021", "-O", "-C", "debuginfo=1", "-o"]);
            c
        }
        Emitter::C => {
            let mut c = Command::new("cc");
            // Generated code leaves helpers unused; warnings would be noise.
            c.args(["-std=c11", "-O2", "-ffp-contract=off", "-g", "-w", "-o"]);
            c
        }
    };
    let output = command
        .arg(&binary)
        .arg(&source)
        .args(if emitter == Emitter::C {
            &["-lm"][..]
        } else {
            &[]
        })
        .output()
        .map_err(|e| BuildError::Toolchain(format!("{}: {e}", emitter.name())))?;
    if !output.status.success() {
        return Err(BuildError::Toolchain(format!(
            "{} rejected the emitted program {}:\n{}",
            emitter.name(),
            source.display(),
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    phases.push(("compile", started.elapsed()));
    Ok(Built {
        binary,
        source,
        tests: program.tests.iter().map(|t| t.name.clone()).collect(),
        test_defs: program.tests.iter().map(|t| t.def).collect(),
        phases,
    })
}

pub struct Outcome {
    /// `passed`, `failed`, or `trap`.
    pub status: String,
    pub code: Option<String>,
    pub message: Option<String>,
    pub elapsed: Duration,
}

/// Runs test `index` of a built binary in its own process.
pub fn run_test(binary: &Path, index: usize) -> Outcome {
    let started = Instant::now();
    let output = Command::new(binary).arg(index.to_string()).output();
    let elapsed = started.elapsed();
    let Ok(output) = output else {
        return Outcome {
            status: "trap".into(),
            code: Some("E_NATIVE_SPAWN".into()),
            message: Some("the test binary could not be started".into()),
            elapsed,
        };
    };
    let stderr = String::from_utf8_lossy(&output.stderr);
    let last = stderr.lines().last().unwrap_or("");
    let field = |name: &str| {
        let key = format!("\"{name}\":\"");
        let start = last.find(&key)? + key.len();
        let end = last[start..].find('"')? + start;
        Some(last[start..end].to_string())
    };
    match field("status") {
        Some(status) => Outcome {
            status,
            code: field("code"),
            message: field("message"),
            elapsed,
        },
        None => Outcome {
            status: "trap".into(),
            code: Some("E_NATIVE_CRASH".into()),
            message: Some(format!(
                "the test process ended without a report ({})",
                output.status
            )),
            elapsed,
        },
    }
}

#[cfg(test)]
mod tests;

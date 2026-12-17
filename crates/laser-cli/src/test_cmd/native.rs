//! @ref LLP 0043.026.001#run-each-root — one driver per arm and entry.
//! Check the complete output before attributing any individual failures.
pub(crate) mod region;
use super::Case;
use laser_emit_c::{
    EmitOptions, compile_c_to_executable, compile_c_to_object, emit_module,
    link_objects_with_c_driver,
};
use laser_ir::{IrModule, ScalarTy, Ty};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    time::{Duration, Instant},
};

pub(super) fn result_type(ty: Ty) -> Option<(&'static str, &'static str, &'static str)> {
    // @ref LLP 0041#exact3-correctness-reports — use the same type in
    // prototypes and output storage, including unsigned 64-bit results.
    Some(match ty.representation() {
        Ty::Scalar(ScalarTy::Bool) => ("bool", "%d", "int"),
        Ty::Scalar(ScalarTy::U8) => ("uint8_t", "%u", "unsigned"),
        Ty::Scalar(ScalarTy::U32) => ("uint32_t", "%u", "unsigned"),
        Ty::Scalar(ScalarTy::U64) => ("uint64_t", "%llu", "unsigned long long"),
        Ty::Scalar(ScalarTy::I32) => ("int32_t", "%lld", "long long"),
        Ty::Scalar(ScalarTy::I64) => ("int64_t", "%lld", "long long"),
        _ => return None,
    })
}

fn driver(tests: &[Case], external: bool) -> String {
    use std::fmt::Write;
    let mut c = String::from("\n#include <stdio.h>\n#include <stdint.h>\n#include <stdbool.h>\n");
    let mut calls = String::new();
    for test in tests {
        let tf = &test.name;
        let (c_ret, conversion, cast) = result_type(test.ty).expect("validated test result");
        if external {
            let _ = writeln!(c, "extern uint32_t laser_{tf}({c_ret} *out_ret);");
        }
        // If a successful return forgets to publish its value, the
        // sentinel must fail for both integer and boolean conventions.
        let sentinel = i32::from(test.ty.representation() != Ty::Scalar(ScalarTy::Bool));
        let _ = writeln!(
            calls,
            r#"    {{ {c_ret} r = {sentinel}; uint32_t st = laser_{tf}(&r); printf("{tf} %u {conversion}\n", (unsigned)st, ({cast})r); }}"#
        );
    }
    // Preserve LF-delimited rows on hosts with text-mode stdout.
    c.push_str("#ifdef _WIN32\n#include <fcntl.h>\n#include <io.h>\n#endif\n");
    c.push_str("int main(void) {\n#ifdef _WIN32\nif (_setmode(_fileno(stdout), _O_BINARY) == -1) return 1;\n#endif\n");
    c.push_str(&calls);
    c.push_str("    return 0;\n}\n");
    c
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> io::Result<Self> {
        for id in 0..1000 {
            let path = env::temp_dir().join(format!("laser_3arm_{}_{id}", process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "cannot reserve test directory",
        ))
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn compile(
    modules: &[IrModule],
    root: usize,
    driver: &str,
    bin: &Path,
    checked: bool,
) -> Result<(), String> {
    let opt = if checked { "-O0" } else { "-O3" };
    let mut objects = Vec::with_capacity(modules.len());
    for (idx, m) in modules.iter().enumerate() {
        let mut c = emit_module(
            m,
            EmitOptions {
                force_all_checks: checked,
                static_internal: idx != root,
                header_inline: false,
                ..EmitOptions::default()
            },
        )
        .c_source;
        if modules.len() == 1 {
            c.push_str(driver);
            return compile_c_to_executable(&c, bin, opt, checked);
        }
        let obj = bin.with_extension(format!("{idx}.o"));
        compile_c_to_object(&c, &obj, opt, checked)
            .map_err(|e| format!("module `{}`: {e}", m.name))?;
        objects.push(obj);
    }
    link_objects_with_c_driver(&objects, driver, bin, opt, checked)
}

// @ref LLP 0043.026.001#final-contract — a blocked pipe must not prevent
// observing the deadline. Each arm runs its own freshly linked binary.
fn execute(bin: &Path, timeout: Duration) -> Result<String, String> {
    with_input(bin, timeout, Stdio::null())
}
fn with_input(bin: &Path, timeout: Duration, input: Stdio) -> Result<String, String> {
    bounded_process(&mut Command::new(bin), bin, timeout, input)
}

fn bounded_process(
    command: &mut Command,
    bin: &Path,
    timeout: Duration,
    input: Stdio,
) -> Result<String, String> {
    let out = bin.with_extension("out");
    let err = bin.with_extension("err");
    let mut child = command
        .stdin(input)
        .stdout(fs::File::create(&out).map_err(|e| e.to_string())?)
        .stderr(fs::File::create(&err).map_err(|e| e.to_string())?)
        .spawn()
        .map_err(|e| format!("cannot launch: {e}"))?;
    let start = Instant::now();
    loop {
        let cause = match child.try_wait() {
            // Expire only a still-running child. Parent scheduling
            // delay is not evidence that a finished child ran too long.
            Ok(Some(status)) if status.success() => {
                return fs::read_to_string(out).map_err(|e| e.to_string());
            }
            Ok(Some(status)) => {
                return Err(format!(
                    "{status}: {}",
                    fs::read_to_string(err).unwrap_or_default()
                ));
            }
            Ok(None) if start.elapsed() < timeout => {
                std::thread::sleep(
                    Duration::from_millis(2).min(timeout.saturating_sub(start.elapsed())),
                );
                continue;
            }
            Ok(None) => format!("native test timeout after {} ms", timeout.as_millis()),
            Err(e) => format!("wait failed: {e}"),
        };
        let _ = child.kill();
        let _ = child.wait();
        return Err(cause);
    }
}

// @ref LLP 0043.044.003#native-failure-rows — a validated row can
// name a trap. Its output slot then has no return-value meaning.
pub(super) struct Row {
    pub raw: String,
    pub status: u32,
}

impl Row {
    pub fn failure(&self) -> Option<String> {
        Some(match self.status {
            0 => return None,
            1 => "LASER_TRAP_BOUNDS".into(),
            2 => "LASER_TRAP_OVERFLOW".into(),
            3 => "LASER_TRAP_DIVZERO".into(),
            4 => "LASER_TRAP_CONTRACT".into(),
            5 => "LASER_TRAP_FUEL".into(),
            // The ABI's debugging code overlaps the user error space.
            99 => "LASER_TRAP_UNSOUND_DELETION or LASER_FAIL + 93".into(),
            n => format!("LASER_FAIL + {}", n - 6),
        })
    }
}

fn rows(out: &str, tests: &[Case]) -> Result<Vec<Row>, String> {
    let mut lines = out.split_terminator('\n');
    let mut result = Vec::with_capacity(tests.len());
    for test in tests {
        let line = lines.next().ok_or("missing native test row")?;
        let mut parts = line.split(' ');
        let name = parts.next();
        let status = parts.next().and_then(|s| s.parse::<u32>().ok());
        let value = parts.next().and_then(|s| s.parse::<i128>().ok());
        let (lo, hi) = match test.ty.representation() {
            Ty::Scalar(ScalarTy::Bool) => (0, 1),
            Ty::Scalar(ty) => ty.bounds().expect("validated integer"),
            _ => unreachable!("validated test result"),
        };
        if !matches!((name, status, value), (Some(id),Some(st),Some(v))
            if id==test.name && (lo..=hi).contains(&v) && line==format!("{id} {st} {v}"))
        {
            return Err(format!("invalid native test row: {line}"));
        }
        result.push(Row {
            raw: line.to_owned(),
            status: status.expect("validated native status"),
        });
    }
    if !out.ends_with('\n') || lines.next().is_some() {
        return Err("unexpected native test output".into());
    }
    Ok(result)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Build {
    Optimized,
    Checked,
}

impl Build {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Optimized => "native-o3",
            Self::Checked => "native-asan-ubsan",
        }
    }
}

pub(super) fn run(
    modules: &[IrModule],
    root: usize,
    tests: &[Case],
    timeout: Duration,
    build: Build,
) -> Result<Vec<Row>, String> {
    let name = build.name();
    let tmp = Scratch::new().map_err(|e| format!("{name}: create test directory: {e}"))?;
    let driver = driver(tests, modules.len() > 1);
    let bin = tmp.0.join(format!("{name}{}", env::consts::EXE_SUFFIX));
    compile(modules, root, &driver, &bin, build == Build::Checked)
        .and_then(|_| execute(&bin, timeout))
        .and_then(|out| rows(&out, tests))
        .map_err(|e| format!("{name}: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_batches_need_exactly_one_row_per_test_in_order() {
        let tests = ["test_a", "test_b"].map(|name| Case {
            name: name.into(),
            ty: Ty::Scalar(ScalarTy::U32),
            status: "not_run",
        });
        assert!(rows("test_a 1 0\ntest_b 0 2\n", &tests).is_ok());
        for bad in [
            "",
            "test_a 0 0\n",
            "test_b 0 0\ntest_a 0 0\n",
            "test_a 0 0\ntest_a 0 0\n",
            "test_a 0 0\ntest_b 0 0\nextra\n",
            "test_a bad 0\ntest_b 0 0\n",
            "test_a 0 0\ntest_b 0 4294967296\n",
            "test_a 0 0\ntest_b 0 -1\n",
            "test_a 0 0\ntest_b 0 +0\n",
            "test_a 0 0\ntest_b 0 0",
            "test_a 0 0\r\ntest_b 0 0\n",
            "test_a 0 0\ntest_b 0 0 0\n",
        ] {
            assert!(rows(bad, &tests).is_err(), "{bad}");
        }
    }
}

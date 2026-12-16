use exact_plan::Plan;
use std::{collections::BTreeSet, path::Path};
mod errors;
mod project;
pub(crate) mod view;

/// Compile for a Rust provider, retaining the generated call records.
pub fn compile_path_for_rust(
    path: &Path,
) -> Result<(Plan, BTreeSet<String>), Vec<crate::CompileError>> {
    driver::compile(path)
}

pub(crate) mod driver;

// Histories are private to one synchronous invocation. No cross-call lease.
pub(crate) struct Calls {
    kind: u32,
    history: Vec<u64>,
}

impl Calls {
    pub(crate) fn new(kind: u32) -> Self {
        Self {
            kind,
            history: Vec::new(),
        }
    }
    pub(crate) fn next(&self) -> [u64; 9] {
        let mut req = [0; 9];
        let status = cli_k::cli_emit_resume(self.kind, 1, 1, &self.history, &mut req).unwrap();
        match status {
            0 | 10 => req[3] = status.into(),
            2 => (),
            _ => panic!("bad request history {status}"),
        }
        req
    }
    pub(crate) fn complete(&mut self, req: [u64; 9], ok: bool, size: usize) {
        self.history.extend([
            req[0],
            req[1],
            req[2],
            u64::from(!ok),
            0,
            0,
            size as u64,
            0,
            0,
        ]);
    }
}

impl Default for RustOptions {
    fn default() -> Self {
        let flags = cli_k::cli_emit_defaults().unwrap();
        Self {
            value_crate: if flags & 1 == 0 {
                ValueCrate::DataSeam
            } else {
                ValueCrate::Plan
            },
            emit_value: flags & 2 != 0,
            emit_sources: flags & 4 != 0,
            emit_json: flags & 8 != 0,
        }
    }
}

pub(crate) fn emit(
    plan: &Plan,
    mut mode: u32,
    extra: &[String],
    exports: Option<&[String]>,
) -> Result<String, String> {
    let mut validation = None;
    let mut completed = 0;
    let bytes = loop {
        match cli_k::cli_emit_plan_step(mode, completed).unwrap() {
            0 => break project::project(plan, extra, exports),
            1 => {
                validation = plan.redecode().err();
                completed = if validation.is_some() { 2 } else { 1 };
            }
            2 => break Vec::new(),
            3 => {
                mode = 21;
                break errors::project(&validation.unwrap());
            }
            _ => unreachable!(),
        }
    };
    let p = &bytes;
    let mut tape = if mode == 17 || mode == 20 {
        vec![0u32; p.len()]
    } else {
        vec![]
    };
    let mut dst = vec![0u8; 8192];
    loop {
        let n = match mode {
            16 => cli_k::cli_module_rust(p, &mut dst),
            17 => cli_k::cli_typescript(p, &mut tape, &mut dst),
            18 => cli_k::cli_rust(p, &mut dst),
            19 => cli_k::cli_rust_json(p, &mut dst),
            20 => cli_k::cli_typescript_exporting(p, &mut tape, &mut dst),
            21 => cli_k::cli_emit_invalid(p, &mut dst),
            _ => cli_k::cli_rust_with_options(p, mode, &mut dst),
        }
        .expect("K emitter trap");
        if n == -1 {
            let next = dst.len().saturating_mul(2).min(u32::MAX as usize);
            assert!(next > dst.len(), "answer exceeds K slice width");
            dst.resize(next, 0);
            continue;
        }
        assert!(
            n >= 1 && n as usize <= dst.len(),
            "invalid emitter result {n}"
        );
        let text = String::from_utf8(dst[1..n as usize].to_vec()).unwrap();
        return match dst[0] {
            0 => Ok(text),
            1 => Err(text),
            _ => unreachable!(),
        };
    }
}
/// Generate the default binding.
pub fn rust(p: &Plan, c: &BTreeSet<String>) -> Result<String, String> {
    emit(p, 18, &c.iter().cloned().collect::<Vec<_>>(), None)
}
/// Generate the JSON binding.
pub fn rust_json(p: &Plan, c: &BTreeSet<String>) -> Result<String, String> {
    emit(p, 19, &c.iter().cloned().collect::<Vec<_>>(), None)
}
/// Generate the selected binding.
pub fn rust_with_options(
    p: &Plan,
    c: &BTreeSet<String>,
    o: &RustOptions,
) -> Result<String, String> {
    let mode = (o.value_crate as u32)
        + 2 * (o.emit_value as u32)
        + 4 * (o.emit_sources as u32)
        + 8 * (o.emit_json as u32);
    emit(p, mode, &c.iter().cloned().collect::<Vec<_>>(), None)
}

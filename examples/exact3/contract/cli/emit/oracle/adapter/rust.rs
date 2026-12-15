use exact_plan::Plan;
use std::{collections::BTreeSet, path::Path};
mod errors;
mod project;
pub(crate) mod view;

/// Compile for a Rust provider, retaining the generated call records.
pub fn compile_path_for_rust(
    path: &Path,
) -> Result<(Plan, BTreeSet<String>), Vec<crate::CompileError>> {
    let mut calls = Calls::new(0);
    let mut source = None;
    let mut root = None;
    let mut parsed = None;
    let mut records = None;
    let mut plan = None;
    let mut names = Vec::new();
    let mut error = None;
    loop {
        let request = calls.next();
        let mut size = 0;
        match request[3] {
            21 => match crate::read_source(path) {
                Ok(v) => source = Some(v),
                Err(e) => error = Some(vec![e]),
            },
            22 => match crate::app_root(path) {
                Ok(v) => root = Some(v),
                Err(e) => error = Some(e),
            },
            23 => {
                match crate::sources::load(path, source.as_ref().unwrap(), root.as_ref().unwrap()) {
                    Ok(v) => {
                        size = v.0.modules.len();
                        parsed = Some(v);
                    }
                    Err(e) => error = Some(e),
                }
            }
            24 => {
                let module = &parsed.as_ref().unwrap().0.modules[request[4] as usize];
                names.extend(crate::modules::records(module).into_iter().map(|s| s.name));
            }
            30 => {
                let mut pool = Vec::new();
                let mut ends = vec![0u32];
                for name in &names {
                    pool.extend_from_slice(name.as_bytes());
                    ends.push(pool.len().try_into().unwrap());
                }
                let mut ids = vec![0; names.len()];
                let n = cli_k::cli_emit_records(&pool, &ends, &mut ids).unwrap();
                records = Some(
                    ids[..usize::try_from(n).unwrap()]
                        .iter()
                        .map(|&i| names[i as usize].clone())
                        .collect(),
                );
            }
            25 => {
                let (file, sources) = parsed.take().unwrap();
                assert_eq!(request[5], 1);
                match crate::compile_loaded(
                    path,
                    root.as_ref().unwrap(),
                    file,
                    sources,
                    contract_lower::CaptureSites::None,
                    false,
                    contract_lower::Profile::Web,
                    None,
                ) {
                    Ok(v) => plan = Some(v.0),
                    Err(e) => error = Some(e),
                }
            }
            0 => return Ok((plan.unwrap(), records.unwrap())),
            10 => return Err(error.unwrap()),
            _ => unreachable!(),
        }
        calls.complete(request, error.is_none(), size);
    }
}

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

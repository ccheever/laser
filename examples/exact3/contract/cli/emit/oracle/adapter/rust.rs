use exact_plan::Plan;
use std::{collections::BTreeSet, path::Path};
mod view;

/// Compile for a Rust provider, retaining the generated call records.
pub fn compile_path_for_rust(
    path: &Path,
) -> Result<(Plan, BTreeSet<String>), Vec<crate::CompileError>> {
    let mut step = 0;
    let mut source = None;
    let mut root = None;
    let mut parsed = None;
    let mut records = None;
    let mut plan = None;
    loop {
        step = cli_k::cli_compile_path_for_rust(step, true).unwrap();
        match step {
            1 => source = Some(crate::read_source(path)?),
            2 => root = Some(crate::app_root(path)?),
            3 => {
                parsed = Some(crate::sources::load(
                    path,
                    source.as_ref().unwrap(),
                    root.as_ref().unwrap(),
                )?)
            }
            4 => {
                let names: Vec<String> = parsed
                    .as_ref()
                    .unwrap()
                    .0
                    .modules
                    .iter()
                    .flat_map(crate::modules::records)
                    .map(|s| s.name)
                    .collect();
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
            5 => {
                let (file, sources) = parsed.take().unwrap();
                plan = Some(
                    crate::compile_loaded(
                        path,
                        root.as_ref().unwrap(),
                        file,
                        sources,
                        contract_lower::CaptureSites::None,
                        false,
                        contract_lower::Profile::Web,
                        None,
                    )?
                    .0,
                );
            }
            0 => return Ok((plan.unwrap(), records.unwrap())),
            _ => unreachable!(),
        }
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
    let bytes = if mode < 16 && mode & 6 == 4 {
        // The writer diagnoses the incompatible flags before it borrows a plan.
        Vec::new()
    } else if mode == 16 {
        view::view(plan, extra, exports)
    } else {
        match plan.redecode() {
            Ok(_) => view::view(plan, extra, exports),
            Err(e) => {
                mode = 21;
                format!("{e:?}").into_bytes()
            }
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
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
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

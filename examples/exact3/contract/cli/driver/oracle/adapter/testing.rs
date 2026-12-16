//! Historical snapshots driven by the K pass log.
use crate::CompileError;
pub use crate::bake::layout::{Frame, compute_layout, compute_layout_with_text};
use cli_k as k;
use exact_plan::Plan;

/// Compile the fixture with historical read semantics.
pub fn compile_snapshot(src: &str) -> (Result<Plan, CompileError>, Vec<CompileError>) {
    compile_at(src, None)
}

/// Compile using this fixture's assets and strings.
pub fn compile_snapshot_at(
    src: &str,
    path: &std::path::Path,
) -> (Result<Plan, CompileError>, Vec<CompileError>) {
    compile_at(src, Some(path))
}

fn compile_at(
    src: &str,
    path: Option<&std::path::Path>,
) -> (Result<Plan, CompileError>, Vec<CompileError>) {
    let mut file = None;
    let mut log = vec![];
    let mut warnings = vec![];
    let mut refusal = None;
    let mut plan = None;
    let root = path.and_then(|p| p.parent());
    let mut strings = None;
    let step = |log: &[u32], imports: bool| match path {
        Some(_) => k::cli_compile_snapshot_at(1, 1, log, imports, root.is_some()).unwrap(),
        None => k::cli_compile_snapshot(1, 1, log, imports).unwrap(),
    };
    let mut imports = false;
    let mut execute = |op: u32,
                       result: Result<(), Vec<CompileError>>,
                       mut notes: Vec<CompileError>| {
        let count = notes.len();
        if let Err(errors) = result {
            notes.extend(errors);
        }
        let mut ids = Vec::new();
        let mut ends = Vec::new();
        for row in &notes {
            ids.extend_from_slice(row.id.as_bytes());
            ends.push(ids.len().try_into().unwrap());
        }
        let mut out = vec![0; (count * 2 + 1).min(u32::MAX as usize)];
        let n = usize::try_from(
            k::cli_snapshot_batch(op, count.try_into().unwrap(), &ids, &ends, &mut out).unwrap(),
        )
        .unwrap();
        warnings.extend(out[..2 * n].chunks_exact(2).map(|key| {
            let mut row = notes[key[0] as usize].clone();
            if key[1] == 2 {
                row.pass = "warning";
            }
            row
        }));
        let failure = out[2 * n];
        if failure != u32::MAX {
            refusal = Some(notes.swap_remove(failure as usize));
        }
        u32::from(failure != u32::MAX)
    };
    let mut op;
    loop {
        op = step(&log, imports);
        let mut notes = Vec::new();
        let result: Result<(), Vec<CompileError>> = match op {
            21 => contract_syntax::parse(src)
                .map(|f| {
                    imports = !f.uses.is_empty();
                    file = Some(f);
                })
                .map_err(one),
            22 => contract_syntax::resolve_clock_timelines(file.as_mut().unwrap()).map_err(one),
            23 => super::params(file.as_mut().unwrap()).map_err(one),
            24 => super::vars(file.as_mut().unwrap())
                .map(|v| notes = v)
                .map_err(one),
            25 => super::compile(src).map(|p| plan = Some(p)).map_err(one),
            26 => super::check_text_profile(file.as_ref().unwrap()).map_err(one),
            27 => super::strings::load(root.unwrap(), path.unwrap()).map(|s| strings = s),
            _ => break,
        };
        let status = execute(op, result, notes);
        log.extend([1, 1, (log.len() / 5) as u32, op, status]);
    }
    let mut checked = None;
    while op > 1 {
        let mut notes = Vec::new();
        let f = file.as_ref().unwrap();
        let result = match op {
            28 => contract_types::check_all(f, false, contract_lower::tags::style, strings.take())
                .map(|c| checked = Some(c))
                .map_err(all),
            29 => contract_lower::check_collection_port(f).map_err(one),
            30 => {
                notes = all(contract_analyze::read_after_assign(
                    checked.as_ref().unwrap(),
                ));
                Ok(())
            }
            31 => contract_analyze::check_all(checked.as_ref().unwrap())
                .map(|_| ())
                .map_err(all),
            32 => {
                let mut lower = vec![];
                let result = contract_lower::lower_all(
                    checked.as_ref().unwrap(),
                    &Default::default(),
                    root,
                    false,
                    contract_lower::Profile::Web,
                    Some(&mut lower),
                );
                notes = all(lower);
                result.map(|(p, _)| plan = Some(p)).map_err(all)
            }
            _ => panic!("unexpected snapshot request {op}"),
        };
        let status = execute(op, result, notes);
        log.extend([1, 1, (log.len() / 5) as u32, op, status]);
        op = step(&log, imports);
    }
    let result = if op == 0 {
        Ok(plan.unwrap())
    } else {
        Err(refusal.unwrap())
    };
    (result, warnings)
}
fn one(e: impl Into<CompileError>) -> Vec<CompileError> {
    vec![e.into()]
}
fn all<T: Into<CompileError>>(v: Vec<T>) -> Vec<CompileError> {
    v.into_iter().map(Into::into).collect()
}

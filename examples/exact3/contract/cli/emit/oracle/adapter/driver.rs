// Dictionary IDs borrow one producer's result through the K call.
// Paths are private to Sources. The lowerer takes that opaque object by
// value, so use K's unit IDs to bind the columns at the producer boundary.
use crate::{CompileError, sources::Sources};
use exact_plan::Plan;
use std::{collections::BTreeSet, path::Path};

fn id(i: usize) -> u32 {
    u32::try_from(i).expect("lease exceeds slice width")
}

fn loaded(mut sources: Sources) -> Sources {
    let mut units = Vec::new();
    for i in 0..sources.paths().len() {
        let index = id(i);
        let home = sources.home(i).map_or(u32::MAX, |_| index);
        units.extend([index, index, home, index, index]);
    }
    let packages: Vec<_> = (0..id(sources.packages.len()))
        .flat_map(|i| [i; 4])
        .collect();
    let paths: Vec<_> = (0..id(sources.consulted.len())).collect();
    let mut dst = vec![u32::MAX; units.len() + packages.len() + paths.len()];
    let n = cli_k::cli_emit_lease(&units, &packages, &paths, &mut dst).unwrap();
    assert_eq!(usize::try_from(n).unwrap(), dst.len());
    let (rows, tail) = dst.split_at(units.len());
    let (deps, reads) = tail.split_at(packages.len());
    let origins = std::mem::take(&mut sources.origins);
    let digests = std::mem::take(&mut sources.digests);
    let texts = std::mem::take(&mut sources.texts);
    let homes = std::mem::take(&mut sources.homes);
    for row in rows.chunks_exact(5) {
        assert_eq!(
            row[0] as usize,
            sources.origins.len(),
            "loader path ID changed"
        );
        sources.origins.push(origins[row[1] as usize].clone());
        if (row[0] as usize) < homes.len() {
            sources.homes.push(if row[2] == u32::MAX {
                None
            } else {
                homes[row[2] as usize].clone()
            });
        }
        sources.digests.push(digests[row[3] as usize].clone());
        sources.texts.push(texts[row[4] as usize].clone());
    }
    let packages = std::mem::take(&mut sources.packages);
    for row in deps.chunks_exact(4) {
        sources.packages.push(crate::sources::Package {
            name: packages[row[0] as usize].name.clone(),
            version: packages[row[1] as usize].version.clone(),
            root: packages[row[2] as usize].root.clone(),
            manifest: packages[row[3] as usize].manifest.clone(),
        });
    }
    let consulted = std::mem::take(&mut sources.consulted);
    sources.consulted = reads
        .iter()
        .map(|&i| consulted[i as usize].clone())
        .collect();
    sources
}

fn publish(input: &[CompileError]) -> Vec<CompileError> {
    let mut fields = Vec::new();
    for (i, e) in input.iter().enumerate() {
        let j = id(i);
        fields.extend([j, j, j, j, e.file.as_ref().map_or(u32::MAX, |_| j), j]);
    }
    let mut dst = vec![u32::MAX; fields.len()];
    let n = cli_k::cli_emit_batch(&fields, &mut dst).unwrap();
    assert_eq!(usize::try_from(n).unwrap(), input.len());
    dst.chunks_exact(6)
        .map(|r| CompileError {
            pass: input[r[0] as usize].pass,
            id: input[r[1] as usize].id.clone(),
            message: input[r[2] as usize].message.clone(),
            span: input[r[3] as usize].span,
            file: if r[4] == u32::MAX {
                None
            } else {
                input[r[4] as usize].file.clone()
            },
            related: input[r[5] as usize].related.clone(),
        })
        .collect()
}

pub(super) fn compile(path: &Path) -> Result<(Plan, BTreeSet<String>), Vec<CompileError>> {
    compile_with_input(path, None)
}

pub(crate) fn compile_with_input(
    path: &Path,
    input: Option<&str>,
) -> Result<(Plan, BTreeSet<String>), Vec<CompileError>> {
    let entries: &[u32] = if input.is_some() { &[0, 0, 0] } else { &[] };
    let mut history = Vec::new();
    let mut texts: Vec<String> = input.into_iter().map(str::to_owned).collect();
    let mut root = None;
    let mut parsed = None;
    let mut plans = Vec::new();
    let mut names = Vec::new();
    let mut records = None;
    let mut errors = Vec::new();
    loop {
        let mut req = [0; 9];
        let status = cli_k::cli_emit_driver(1, 0, 0, entries, &history, &mut req).unwrap();
        match status {
            0 => return Ok((plans.swap_remove(req[4] as usize), records.unwrap())),
            10 => return Err(publish(&errors)),
            2 => (),
            _ => panic!("invalid compiler turn {status}"),
        }
        let mut size = 0;
        let mut value = 0;
        let path = [path][req[6] as usize];
        match req[3] {
            21 if req[4] != u64::from(u32::MAX) => value = req[4] as usize,
            21 => match crate::read_source(path) {
                Ok(s) => {
                    value = texts.len();
                    texts.push(s);
                }
                Err(e) => errors = vec![e],
            },
            22 => match crate::app_root(path) {
                Ok(r) => root = Some(r),
                Err(e) => errors = e,
            },
            23 => match crate::sources::load(path, &texts[req[8] as usize], root.as_ref().unwrap())
            {
                Ok((file, sources)) => {
                    size = file.modules.len();
                    parsed = Some((file, loaded(sources)));
                }
                Err(e) => errors = e,
            },
            24 => {
                let module = &parsed.as_ref().unwrap().0.modules[req[4] as usize];
                names.extend(crate::modules::records(module).into_iter().map(|s| s.name));
            }
            30 => {
                let mut pool = Vec::new();
                let mut ends = vec![0];
                for name in &names {
                    pool.extend_from_slice(name.as_bytes());
                    ends.push(id(pool.len()));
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
                assert_eq!(req[5], 1);
                let (file, sources) = parsed.take().unwrap();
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
                    Ok((plan, _)) => {
                        value = plans.len();
                        plans.push(plan);
                    }
                    Err(e) => errors = e,
                }
            }
            _ => unreachable!(),
        }
        history.extend([
            req[0],
            req[1],
            req[2],
            u64::from(!errors.is_empty()),
            req[3],
            value as u64,
            (size + errors.len()) as u64,
            req[7],
            req[6],
        ]);
    }
}

// The exact source snapshot is an overlay at the entry path. The opaque
// lowering result stays live until the driver publishes its ID or batch.
pub(crate) fn compile_source_all(path: &Path, input: &str) -> Result<Plan, Vec<CompileError>> {
    let supplied = [input];
    let mut history = Vec::new();
    let mut errors = Vec::new();
    let mut plans = Vec::new();
    loop {
        let mut req = [0; 9];
        let status = cli_k::cli_emit_driver(3, 0, 0, &[0, 0, 0], &history, &mut req).unwrap();
        match status {
            0 => return Ok(plans.swap_remove(req[4] as usize)),
            10 => {
                assert_eq!(req[5] as usize, errors.len());
                return Err(publish(&errors));
            }
            2 => (),
            _ => panic!("invalid snapshot turn {status}"),
        }
        let mut value = 0;
        match req[3] {
            21 => value = req[4],
            31 => {
                let path = [path][req[6] as usize];
                match crate::compile_path_output(path, supplied[req[8] as usize], false) {
                    Ok((plan, _)) => {
                        value = plans.len() as u64;
                        plans.push(plan);
                    }
                    Err(e) => errors = e,
                }
            }
            _ => unreachable!(),
        }
        history.extend([
            req[0],
            req[1],
            req[2],
            u64::from(!errors.is_empty()),
            req[3],
            value,
            errors.len() as u64,
            req[7],
            req[6],
        ]);
    }
}

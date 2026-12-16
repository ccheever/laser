// The K request selects the next producer. Files, plans and errors
// remain in their original Rust types across synchronous callbacks.
fn component_text(src: &str, mode: u32) -> Result<Plan, CompileError> {
    let mut file = None;
    let mut plan = None;
    let mut errors = Vec::new();
    let mut last = 0;
    loop {
        let request =
            cli_k::cli_component_request(mode, last, errors.len().try_into().unwrap()).unwrap();
        let stage = u32::try_from(request & u64::from(u32::MAX)).unwrap();
        match stage {
            0 => return Ok(plan.take().unwrap()),
            1 => {
                assert_eq!(request >> 32, 1);
                return Err(component_errors(errors, true).remove(0));
            }
            12 => match contract_syntax::parse(src) {
                Ok(f) => file = Some(f),
                Err(e) => errors.push(e.into()),
            },
            _ => {
                let f = file.as_mut().unwrap();
                let step: Result<(), CompileError> = match stage {
                    13 => contract_syntax::resolve_clock_timelines(f).map_err(Into::into),
                    14 => params(f),
                    15 => vars(f).map(drop),
                    16 => sources::check_text_data_decls(f).map_err(Into::into),
                    17 => component_imports(f),
                    18 => check_text_profile(f),
                    19 => {
                        match component_lower(f, mode) {
                            Ok(p) => plan = Some(p),
                            Err(batch) => errors = batch,
                        }
                        Ok(())
                    }
                    _ => panic!("rejected component request {request}"),
                };
                if let Err(e) = step {
                    errors.push(e);
                }
            }
        }
        last = stage;
    }
}

fn component_lower(file: &File, mode: u32) -> Result<Plan, Vec<CompileError>> {
    match mode {
        0 => compile_file_output(file, None, None, false, contract_lower::Profile::Web)
            .map(|(plan, _)| plan),
        1 => compile_file_inline(
            file,
            None,
            None,
            CaptureSites::None,
            contract_lower::Profile::Web,
        )
        .map(|(plan, _)| plan),
        _ => {
            let tier = match mode {
                2 => ComponentTier::Inline,
                3 => ComponentTier::Defs,
                4 => ComponentTier::Frames,
                _ => unreachable!(),
            };
            let checked = contract_types::check(file, contract_lower::tags::style)
                .map_err(CompileError::from)?;
            let analysis = contract_analyze::check(&checked).map_err(CompileError::from)?;
            contract_lower::lower_at_tier(&checked, &analysis, None, tier)
                .map_err(|e| vec![CompileError::from(e)])
        }
    }
}

fn component_errors(batch: Vec<CompileError>, first: bool) -> Vec<CompileError> {
    const ROWS: usize = u32::MAX as usize / 6;
    if batch.len() > ROWS {
        return batch
            .chunks(ROWS)
            .take(if first { 1 } else { usize::MAX })
            .flat_map(|chunk| component_error_chunk(chunk, first))
            .collect();
    }
    component_error_chunk(&batch, first)
}

fn component_error_chunk(batch: &[CompileError], first: bool) -> Vec<CompileError> {
    let ids = batch
        .iter()
        .enumerate()
        .map(|(i, e)| {
            if e.file.is_none() {
                u32::MAX
            } else {
                i.try_into().unwrap()
            }
        })
        .collect::<Vec<_>>();
    let mut dst = vec![0; ids.len() * 6];
    let n = cli_k::cli_component_errors(&ids, first, &mut dst).unwrap();
    dst[..usize::try_from(n).unwrap() * 6]
        .chunks_exact(6)
        .map(|r| CompileError {
            pass: batch[r[0] as usize].pass,
            id: batch[r[1] as usize].id.clone(),
            message: batch[r[2] as usize].message.clone(),
            span: batch[r[3] as usize].span,
            file: if r[4] == u32::MAX {
                None
            } else {
                batch[r[4] as usize].file.clone()
            },
            related: batch[r[5] as usize].related.clone(),
        })
        .collect()
}

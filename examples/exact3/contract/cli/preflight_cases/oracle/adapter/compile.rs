fn run_text(src: &str, warned: bool) -> (Result<Plan, CompileError>, Vec<CompileError>) {
    let mut warnings = Vec::new();
    let mut file = None;
    let mut result = None;
    let mut stage = cli_k::cli_preflight_cases_step(warned, 0, 0).unwrap();
    loop {
        let reply: Result<(), CompileError> = (|| {
            if stage == 12 {
                file = Some(contract_syntax::parse(src)?);
                return Ok(());
            }
            let file = file.as_mut().unwrap();
            match stage {
                13 => contract_syntax::resolve_clock_timelines(file)?,
                14 => { params(file)?; }
                15 => {
                    let extra = vars(file)?;
                    if warned { warnings.extend(extra); }
                }
                16 => sources::check_text_data_decls(file)?,
                17 => { /* use check */ }
                18 => check_text_profile(file)?,
                19 => {
                    let profile = contract_lower::Profile::Web;
                    let output = if warned {
                        compile_file_warned(file, None, None, CaptureSites::None, profile, &mut warnings)
                    } else {
                        compile_file_output(file, None, None, false, profile)
                    };
                    result = Some(output.map_err(first)?.0);
                }
                _ => panic!("unexpected compile request {stage}"),
            }
            Ok(())
        })();
        stage = cli_k::cli_preflight_cases_step(warned, stage, u32::from(reply.is_err())).unwrap();
        match stage {
            0 => return (Ok(result.unwrap()), warnings),
            1 => return (Err(reply.unwrap_err()), warnings),
            _ => reply.unwrap(),
        }
    }
}

fn ordered_warnings(rows: &mut Vec<CompileError>) {
    let limit = u32::try_from(rows.len()).expect("warning count exceeds K slice limit");
    let ranks: Vec<_> = rows.iter().map(|row| u32::from(warning_rank(row))).collect();
    let mut order = vec![u32::MAX; rows.len()];
    assert!(cli_k::cli_preflight_cases_warnings(&ranks, limit, &mut order).unwrap());
    let mut storage: Vec<_> = rows.drain(..).map(Some).collect();
    rows.extend(order.iter().map(|&i| storage[i as usize].take().unwrap()));
}

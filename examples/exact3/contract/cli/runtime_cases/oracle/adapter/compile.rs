pub fn compile(src: &str) -> Result<Plan, CompileError> {
    let mut file = None;
    let mut output = None;
    let mut progress = 0;
    loop {
        let stage = runtime_driver::cli_runtime_compile(progress, 0).unwrap();
        let result: Result<(), CompileError> = match stage {
            0 => return Ok(output.unwrap()),
            12 => contract_syntax::parse(src).map(|f| file = Some(f)).map_err(Into::into),
            13 => contract_syntax::resolve_clock_timelines(file.as_mut().unwrap()).map_err(Into::into),
            14 => params(file.as_mut().unwrap()).map_err(Into::into),
            15 => vars(file.as_mut().unwrap()).map(|_| ()),
            16 => sources::check_text_data_decls(file.as_ref().unwrap()).map_err(Into::into),
            17 => runtime_check_use(file.as_ref().unwrap()),
            18 => check_text_profile(file.as_ref().unwrap()),
            19 => compile_file_output(file.as_ref().unwrap(), None, None, false, contract_lower::Profile::Web)
                .map(|(plan, _)| output = Some(plan)).map_err(first),
            _ => panic!("invalid K pass request {stage}"),
        };
        if let Err(error) = result {
            assert_eq!(runtime_driver::cli_runtime_compile(progress, 1).unwrap(), 1);
            return Err(error);
        }
        progress += 1;
    }
}

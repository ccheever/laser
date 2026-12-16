let file=std::cell::OnceCell::new();
    let mut types=None;
    let mut analysis=None;
    let mut failures=vec![];
    let mut stage=0;
    loop {
        match stage {
            0=>match contract_syntax::parse(src) {
                Ok(v)=>assert!(file.set(v).is_ok()),
                Err(e)=>failures.push(e.to_string()),
            },
            1=>match contract_types::check(file.get().unwrap(),crate::tags::style) {
                Ok(v)=>types=Some(v),
                Err(e)=>failures.push(e.to_string()),
            },
            2=>match contract_analyze::check(types.as_ref().unwrap()) {
                Ok(v)=>analysis=Some(v),
                Err(e)=>failures.push(e.to_string()),
            },
            3=>if let Err(errs)=crate::lower_all(types.as_ref().unwrap(),analysis.as_ref().unwrap(),
                asset_root,false,crate::Profile::Web,None) {
                failures.extend(errs.into_iter().map(|e|e.to_string()));
                return match crate::cl_ffi::cl_editor_grammar_check_source(stage,1).unwrap() {
                    5=>Err(failures),
                    _=>unreachable!(),
                }
            },
            4=>return Ok(()),
            5=>return Err(failures),
            _=>unreachable!(),
        }
        stage=crate::cl_ffi::cl_editor_grammar_check_source(stage,u32::try_from(failures.len()).unwrap()).unwrap();
    }

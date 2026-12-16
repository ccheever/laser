    let mut design=None;
    let mut folding=None;
    let mut lower=Vec::new();
    let mut errors=Vec::new();
    let mut state=0;
    loop {
        state=cli_k::cli_fold_with(state,lower.is_empty() && errors.is_empty()).unwrap();
        match state {
            1=>match exact_forma::parse(text){Ok(d)=>design=Some(d),Err(e)=>errors=e},
            2=>lower=contract_lower::join_package_designs(design.clone(),&app.packages).1,
            3=>match exact_forma::check_design_cached(laid(design.as_ref().unwrap(),app,file),vocab){
                Ok(f)=>folding=Some(f),
                Err(e)=>errors=e
            },
            4=>lower=contract_lower::package_references(folding.as_ref().unwrap(),&app.packages,&app.tokens,&app.identities),
            5=>errors=params::entry_errors(design.as_ref().unwrap(),&app.tokens,&app.identities).into_iter().map(|(line,col,e)|exact_forma::Diagnostic{id:e.id,message:e.message,line,col}).collect(),
            6=>return Ok((folding.unwrap(),design.unwrap())),
            7=>return Err(errors),
            8=>return Err(lower.into_iter().map(|e|packaged(e,app)).collect()),
            _=>unreachable!()
        }
    }

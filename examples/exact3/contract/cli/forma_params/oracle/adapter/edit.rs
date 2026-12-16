    let path=crate::sources::design_path_in(cx,app);
    let params=path.as_ref().map(|_|params_of_in(cx,app));
    let message=buffer(|dst|cli_k::cli_edit_design_token(path.is_some(),params.as_ref().is_some_and(|p|p.failed),dst).unwrap()).unwrap();
    if !message.is_empty(){return Err(message)}
    let path=path.unwrap();
    let params=params.unwrap();

    let parent=app.parent();
    let named=parent.and_then(|dir|{
        let text=std::fs::read_to_string(dir.join("app.json")).ok()?;
        let manifest=serde_json::from_str::<serde_json::Value>(&text).ok()?;
        Some(dir.join(manifest.get("forma")?.as_str()?))
    });
    let beside=parent.map(|dir|dir.join("app.forma"));
    let is_app=app.file_name()==Some("app.contract".as_ref());
    let probe=named.is_none() && is_app;
    let exists=probe && beside.as_ref().is_some_and(|p|p.is_file());
    let overlay=probe && !exists && beside.as_ref().is_some_and(|p|cx.has_design_overlay(p));
    let path=match cli_k::cli_design_path_in(parent.is_some(),if named.is_some(){0}else{u32::MAX},is_app,exists,overlay,1).unwrap(){
        0=>named,1=>beside,_=>None,
    };
    let params=path.as_ref().map(|_|params_of_in(cx,app));
    let message=buffer(|dst|cli_k::cli_edit_design_token(path.is_some(),params.as_ref().is_some_and(|p|p.failed),dst).unwrap()).unwrap();
    if !message.is_empty(){return Err(message)}
    let path=path.unwrap();
    let params=params.unwrap();

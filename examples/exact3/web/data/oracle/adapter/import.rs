    let mut path=parent.join(name);
    let ext=path.extension();
    let kind=k::web_data_import(name.as_bytes(),ext.is_some(),ext.and_then(|s|s.to_str()).unwrap_or_default().as_bytes()).unwrap();
    match kind {
        2=>{},
        3=>{path.set_extension("ts");},
        4=>return Err(format!("expected a .ts module for {name:?}")),
        _=>return Err(format!("app.ts needs a relative named TypeScript import for {name:?}")),
        // The extension must be checked again after set_extension. A path
        // ending in ".." may have no file name on which to set one.
    }
    let ext=path.extension();
    if k::web_data_import(name.as_bytes(),ext.is_some(),ext.and_then(|s|s.to_str()).unwrap_or_default().as_bytes()).unwrap()!=2 {
        return Err(format!("expected a .ts module for {name:?}"))
    }
    let resolved=resolve(&path);
    let file=resolved.as_ref().ok();
    let inside=file.is_some_and(|p|p.starts_with(root));
    match k::web_data_module_path(file.is_some(),inside,inside&&file.unwrap().is_file()).unwrap(){
        0=>Ok(resolved.unwrap()),
        1=>Err(format!("missing TypeScript module {name:?}")),
        _=>Err(format!("TypeScript module {name:?} must be a file inside the app directory"))
    }
}

    effects.done(0);
    let dir=parent(Path::new(input));
    let module=dir.join("app.ts");
    let declaration=format!("{input}.d.ts");
    let source_map=map.as_ref().expect("build captures its source map");
    let mut declarations=None;
    let mut built_ts=None;
    let mut bytes=Vec::new();
    let mut map_json=None;
    let code;
    loop {
        let op=effects.request();
        let flags=effects.ticket[5];
        let mut value=0;
        match op {
            33 => {
                if let Err(errors)=contract::check_plan_target(&plan,options.path(effects.ticket[4]),map.as_ref(),Path::new(input)) {
                    return report_all(session,&errors,&warnings,json,1);
                }
            }
            34 => value=Path::new(&declaration).is_file() as i64,
            35 => value=module.exists() as i64,
            36 => {
                declarations=match source_map.publication_declarations(&plan,flags&192!=0,false) {
                    Ok(types)=>types,
                    Err(message)=>return report(&error("contract-types",message,Some(input)),json,1),
                };
                value=declarations.is_some() as i64;
            }
            37 => {
                let d=declarations.as_ref().unwrap();
                let source_plan=d.widget_sources.as_ref().unwrap_or(&plan);
                built_ts=match ts::build(options,source_plan,&module,&d.text) {
                    Ok(built)=>Some(built),
                    Err(refusal)=>return report_all(session,&[refusal],&warnings,json,1),
                };
            }
            38 => value=(std::fs::read(&declaration).ok().as_deref()!=Some(declarations.as_ref().unwrap().text.as_bytes())) as i64,
            39 => {
                bytes=plan.encode();
                map_json=contract::module_plan_map(&plan,&bytes,source_map,flags&4!=0);
            }
            40 => {
                let output=options.path(effects.ticket[4]);
                let map_path=format!("{output}.map.json");
                let admission_path=contract::package_admission_path(Path::new(output));
                let admission_json=contract::saved_package_admission(&bytes,source_map,
                    declarations.as_ref().filter(|d|d.replay).map(|d|d.text.clone()));
                let mut sidecars=Vec::new();
                if let Some(text)=&map_json {sidecars.push((Path::new(&map_path),text.as_bytes()));}
                sidecars.push((admission_path.as_path(),admission_json.as_bytes()));
                let types=(flags&256!=0).then(||(Path::new(&declaration),declarations.as_ref().unwrap().text.as_bytes()));
                let result=if let Some(built)=&built_ts {
                    ts::publish_ts(Path::new(output),&bytes,&sidecars,built,types)
                } else {
                    contract::publish_plan(Path::new(output),&bytes,sidecars.into_iter().chain(types)
                        .map(|(path,bytes)|(path,Some(bytes))))
                };
                if let Err(err)=result {return report(&err,json,1);}
            }
            41 => if let Err(err)=write_output(&declaration,declarations.as_ref().unwrap().text.as_bytes()) {
                return report(&err,json,1);
            },
            45 => {code=effects.finish();break;}
            _ => unreachable!(),
        }
        effects.done(value);
    }
    if effects.ticket[5]&256!=0 && !json {
        eprintln!("{declaration}: regenerated, since a source's signature changed (the types app.ts imports)");
    }

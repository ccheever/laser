"""Replace the script assembly sites with calls to the generated bindings."""
def install(body,patch):
    body=patch(body,'    if crate::routes::enabled(plan) || census.development','    let extended = sources::extended(plan);','''
    let routes=crate::routes::enabled(plan);
    let path=|tx| web_resource_script_path(routes as u8,census.development as u8,
        plan.router.is_some() as u8,tx,(!plan.mutations.is_empty()) as u8).unwrap();
    let first=path(0);
    match if first==1 || first==2 { first } else { path(transactional(plan) as u8) } {
        1=>return crate::routes::script(plan,page,census),
        2=>return crate::mutation::script(plan,page,census,census.development,None),
        3=>return Err("resource routes or mutations".into()),
        0=>(),
        _=>unreachable!()
    }
    let mut js=String::new();
''')
    body=body.replace('    let maximum_start = js.len();','')
    body=patch(body,'    if extended {\n        js.push_str(&sources::helpers','    for (id, r) in plan.resources','''
    let init=js;
    let helpers=if extended { sources::helpers(plan) } else { String::new() };
    let mut js=String::new();
    let mut names=String::new();
    let mut ends=vec![];
    for f in plan.fetches.iter() {
        names.push_str(plan.str(plan.sources[f.source.0 as usize].name));
        ends.push(names.len().try_into().unwrap());
    }
''')
    body=patch(body,'        let fetch = plan\n            .fetches','            let args = sources::arguments','''
        let index=web_resource_fetch(plan.str(r.source).as_bytes(),names.as_bytes(),&ends).unwrap();
        if index==-4 { return Err("resource needs a declared source".into()); }
        let fetch=&plan.fetches[usize::try_from(index).unwrap()];
        let kind=web_resource_request_kind(fetch.params.len.into(),r.args.len.into(),
                sources::carried(plan,fetch) as u8,plan.str(fetch.body).as_bytes()).unwrap();
        if kind==-5 { return Err("resource source argument count".into()); }
        let request=if kind==1 {
''')
    body=patch(body,'            if fetch.params.len != r.args.len {','            for (part, arg) in fetch.params','')
    body=patch(body,'    js.push_str(if turned {','    let view_body = children','    let rows=js;\n')
    body=patch(body,'    js.push_str(&view_body);','    let template=draft','    let mut js=String::new();\n')
    body=patch(body,'    if extended {\n        runtime = runtime','    if turned {','''
    if extended {
        runtime=runtime_patch(0,&runtime,"")?;
        runtime=runtime_patch(1,&runtime,"")?;
    }
''')
    body=patch(body,'    js.push_str(&page.cold.activation());','    let runtime = crate::number_rows::wire','''
    let activation=page.cold.activation();
    let runtime=runtime_patch(2,&runtime,&page.cold.bind_action(plan,false))?;
''')
    body=patch(body,'    let runtime = runtime.as_str();','    page.activation = crate::expr::script','''
    let runtime=if plan.nodes.iter().any(|n|!n.handlers.is_empty() && crate::admission::repeated(plan,n.parent,n.arm)) {
        runtime_patch(3,&runtime,"")?
    } else { runtime };
    census.handler_count(plan,census.emitted_handlers)?;
    let maximum=crate::list_maximum::runtime(plan,false,crate::list_maximum::Carrier::Resource);
    let js=fields(&[&maximum,&init,&helpers,&rows,&view_body,&view_fns,&js,&activation,&runtime],&[],|v|draft(v[8].len()+v[4].len()+v[3].len()+512,|dst|
        web_resource_emit(extended as u8,sources::has_record(plan) as u8,turned as u8,page.cold.actions() as u8,
            v[0].as_bytes(),v[1].as_bytes(),v[2].as_bytes(),v[3].as_bytes(),v[4].as_bytes(),v[5].as_bytes(),v[6].as_bytes(),v[7].as_bytes(),v[8].as_bytes(),dst).unwrap()))?;
''')
    body=body.replace('    let runtime = crate::number_rows::wire(plan, runtime, false)?;', """
    let parsed=crate::expr::Helper::Parsed.needed(plan) as u8;
    let populated=(!plan.resources.is_empty()) as u8;
    let runtime=draft(runtime.len()+512,|dst|
        web_resource_numbers(parsed,populated,runtime.as_bytes(),dst).unwrap()).map_err(|why|{
        if why=="resource ABI -4" {
            draft(160,|dst|web_resource_number_error(dst).unwrap()).unwrap()
        } else { why }
    })?;
""")
    body=body.replace('    page.activation = crate::expr::script(plan, js, false, false, census)?;', """
    let head=crate::head::helper(plan,census);
    let helpers=plan.facts.expr_helpers.get().definitions(plan.facts.development,false)?;
    let encoder=crate::routes::encoder(plan,false);
    page.activation=fields(&[&js,&head,&helpers,&encoder],&[],|v|draft(512,|dst|
        web_resource_finish(v[0].as_bytes(),v[1].as_bytes(),v[2].as_bytes(),v[3].as_bytes(),dst).unwrap()))?;
""")
    return body

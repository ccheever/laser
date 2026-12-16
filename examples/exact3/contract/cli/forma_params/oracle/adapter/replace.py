def splice(s,start,end,text):
    a=s.index(start)
    b=s.index(end,a)
    return s[:a]+text+s[b:]

def params(s):
    from pathlib import Path
    s=splice(s,'fn words(text:',"/// The IR's tokens with every",Path(__file__).with_name('components.rs').read_text()+'\n')
    s=splice(s,'fn short(p:',"/// The IR's `library`",'')
    s=splice(s,'    let mut groups:', '    let resolver = params::Resolver', '    let groups=group_members(app);\n')
    s=s.replace('let reach = Reach::new','let mut reach = Reach::new')
    s=splice(s,'    let sharing = sharing','        let list: Vec<Value>',"""    for members in &groups {
        let identity=&members[0].0.identity.as_str();
""")
    s=s.replace('.map(|q| {\n                let attr', '.map(|(q,offset)| {\n                let attr')
    s=splice(s,"                // Each token or icon the default", "                let num =", """                let pinned=reach.pinned(app,q,set);
                let short=(offset!=u32::MAX).then(||format!("{}.{}",&q.identity[offset as usize..],q.param.name));
""")
    s=s.replace('short(q, &sharing)','short')
    s=s.replace('OnceLock<params::Shown>','OnceLock<Spelling>')
    s=s.replace('f.write_str("ShownIndex")','f.write_str(&buffer(|dst| cli_k::cli_shown_index_fmt_debug(dst).unwrap()).unwrap())')
    s=splice(s,'        self.shown_index','\n    }','''        let table=self.shown_index.0.get_or_init(||Spelling::new(self));
        buffer(|dst|cli_k::cli_app_params_shown(message.as_bytes(),&table.data,&table.slots,&table.lengths,dst).unwrap()).unwrap()''')
    s=splice(s,'        Err(e) if e.kind()','    let dir = app_contract','''        Err(e) => return failed_load(if e.kind()==std::io::ErrorKind::NotFound {1} else {2},false),
    };
    let Ok(root)=crate::app_root(app_contract) else {return failed_load(0,false)};
''')
    s=s.replace('    match crate::sources::load_in(cx, app_contract, &src, &root) {',"""    let result=crate::sources::load_in(cx, app_contract, &src, &root);
    match cli_k::cli_params_of(0,true,result.is_ok()).unwrap() {
        0 => {let (file,sources)=result.ok().unwrap();""").replace('        Ok((file, sources)) => AppParams {','        AppParams {')
    s=s.replace('        },\n        // Its packages','        }},\n        // Its packages')
    s=splice(s,'        Err(_) => AppParams {','\n    }\n}', """        3 => AppParams {failed:true,package_roots:crate::source_graph(app_contract).packages.into_iter().filter_map(|p|p.root.canonicalize().ok()).collect(),..AppParams::default()},
        _=>unreachable!(),""")
    s=splice(s,'                    !c.anatomy','\n                })','''                    cli_k::cli_fp_member(c.anatomy.parts.len().try_into().unwrap(),c.params.identity.is_some(),c.params.identity.as_ref().is_some_and(|i|file.library.contains(i))).unwrap()''')
    s=splice(s,'    d.message = contract_lower','\n}', '    fp_relocate(d,app)')
    s=splice(s,'    let mut d = d.clone();','\n}', '    fp_located(d,app,design)')
    return s.replace('n.starts_with(params::PREFIX)','cli_k::cli_hide(n.as_bytes()).unwrap()')

def uses(s):
    s=splice(s,'    let mut found = BTreeSet::new();','\n}', '''    let names:Vec<_>=names.collect();
    let b=crate::fp::aliases(token,&names);
    let mut ids=vec![0;names.len()];
    let n=cli_k::cli_aliases(&b.0,&mut ids).unwrap();
    ids[..usize::try_from(n).unwrap()].iter().map(|&i|names[i as usize].0.to_string()).collect()''')
    s=splice(s,'        let via = if site.tokens','        // The loader', '''        let b=crate::fp::motion(token,aliases,&site.tokens);
        let via=match cli_k::cli_motion_sites(&b.0).unwrap() {
            -2=>continue,
            -1=>None,
            i=>Some(json!({"token":site.tokens[i as usize]}))
        };
''')
    return splice(s,'            let read = reads','            for site in nodes_at', '''            let b=crate::fp::icons(&identity,reads,params,&said);
            let i=cli_k::cli_icon_sites(&b.0).unwrap();
            if i<0 {return}
            let via=reads.iter().map(|t|&t.1).chain(params.iter().map(|t|&t.3)).nth(i as usize).unwrap().clone();
''')

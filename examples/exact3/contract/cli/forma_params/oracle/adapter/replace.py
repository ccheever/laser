def splice(s,start,end,text):
    a=s.index(start)
    b=s.index(end,a)
    return s[:a]+text+s[b:]

def params(s):
    s=s.replace('OnceLock<params::Shown>','OnceLock<Spelling>')
    s=s.replace('f.write_str("ShownIndex")','f.write_str(&buffer(|dst| cli_k::cli_shown_index_fmt_debug(dst).unwrap()).unwrap())')
    s=splice(s,'        self.shown_index','\n    }','''        let table=self.shown_index.0.get_or_init(||Spelling::new(self));
        buffer(|dst|cli_k::cli_app_params_shown(message.as_bytes(),&table.data,&table.slots,&table.lengths,dst).unwrap()).unwrap()''')
    s=splice(s,'        Err(e) if e.kind()','    let dir = app_contract','''        Err(e) => return failed_load(if e.kind()==std::io::ErrorKind::NotFound {1} else {2},false,Vec::new),
    };
    let Ok(root)=crate::app_root(app_contract) else {return failed_load(0,false,Vec::new)};
''')
    s=s.replace('Ok((file, sources)) => AppParams {','Ok((file, sources)) => {assert_eq!(cli_k::cli_params_of(0,true,true).unwrap(),0); AppParams {')
    s=s.replace('        },\n        // Its packages','        }},\n        // Its packages')
    s=splice(s,'        Err(_) => AppParams {','\n    }\n}', '''        Err(_) => failed_load(0,true,|| crate::source_graph(app_contract).packages.into_iter().filter_map(|p|p.root.canonicalize().ok()).collect()),''')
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

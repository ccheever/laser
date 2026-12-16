def select(s,replace):
    s=replace(s,"receipt_paths","""
        let paths:Vec<_>=unit.paths.iter().chain(self.selection_packages(unit).filter_map(|p|self.inputs.get(p)).flatten()).collect();
        let n=ffi::lo_receipts_paths(unit.gate(),unit.paths.len() as u32,paths.len() as u32).unwrap();
        assert!(n<=paths.len() as u64);
        paths.into_iter().take(n as usize)""")
    s=s.replace("let mut packages: BTreeSet<_>", "let mut packages: Vec<_>")
    s=s.replace("        packages\n    }","        port_order(&packages,true).into_iter().map(|i|packages[i as usize]).collect()\n    }")
    s=s.replace("let mut names = common.clone();","")
    start=s.index("for prefix in prefixes")
    end=s.index("port_parts(self,&names",start)
    s=s[:start]+"let names=port_candidates(self,common,unit.whole_tables,prefixes);\n        "+s[end:].replace("port_parts(self,&names","port_parts(self,names")
    s=s.replace("rows.sort();","""let indices=port_order(&rows.iter().map(String::as_str).collect::<Vec<_>>(),false);
            let rows:Vec<_>=indices.iter().map(|&i|&rows[i as usize]).collect();""")
    start=s.index("// A globbed membership")
    end=s.index("let closure:",start)
    s=s[:start]+"""let known:Vec<_>=packages.iter().filter_map(|p|self.packages.get(*p)
                    .map(|v|(*p,v.directory.as_str()))).collect();
                """+s[end:]
    start=s.index("let dependencies: Vec<_>")
    end=s.index("return Some(format!",start)
    return s[:start]+"""let mut text=Text::default();
                let m=text.words(members.iter().map(String::as_str));
                let e=text.words(excluded.iter().map(String::as_str));
                let d=text.words(known.iter().map(|(_,p)|*p));
                let k=text.words(keys.iter().copied());
                let deps=text.words(dependencies.keys().map(String::as_str));
                let mut flags=vec![0;known.len()+deps.len()];
                match ffi::lo_receipts_workspace(&m,&e,&d,&k,&deps,&text.0,&mut flags).unwrap() {
                    1=>return Some(value.to_string()),
                    0=>{},
                    _=>unreachable!(),
                }
                let membership:Vec<_>=known.iter().zip(&flags).map(|((p,_),&flag)|(*p,flag!=0)).collect();
                let dependencies:Vec<_>=dependencies.iter().zip(&flags[known.len()..])
                    .filter_map(|(pair,&flag)|(flag!=0).then_some(pair)).collect();
                """+s[end:]

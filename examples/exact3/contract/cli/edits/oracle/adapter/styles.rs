/// Migrate retired syntax and scoped style values in one file.
pub fn migrate_source(source:&str) -> Result<String, Vec<SyntaxError>> {
    let migrated=contract_syntax::migrate::migrate(source)?;
    let mut stack=vec![0;16];
    loop {
        match cli_k::styles::cli_migrate_source(migrated.as_bytes(),&mut stack).unwrap(){
            0 => return Ok(migrated),
            1 => break,
            -1 => stack.resize((stack.len()*2).min(u32::MAX as usize),0),
            e => panic!("unexpected text status {e}"),
        }
    }
    match inline(&migrated) {
        Ok(Some(out)) => Ok(out),
        Ok(None) => Ok(migrated),
        Err(error) if !cli_k::editor::cli_editor_remap(source.as_bytes(),migrated.as_bytes()).unwrap() => Err(vec![error]),
        Err(error) => Err(vec![original_location(source, &migrated, error)]),
    }
}

impl crate::CompileSession {
    /// Migrate a source using this session's import policy.
    pub fn migrate_path_source(&mut self, path:&std::path::Path, source:&str) -> Result<String, Vec<SyntaxError>> {
        let mut after=migrate_source(source)?;
        let step=cli_k::styles::cli_crate_compile_session_migrate_path_source;
        match step(0,after.as_bytes(),true,false,false,false,0).unwrap() {
            0 => return Ok(after),
            1 => (),
            _ => unreachable!(),
        }
        let root=crate::app_root(path);
        let policy=self.workspace_policy();
        let outside=policy.is_some_and(|p|root.as_ref().is_ok_and(|r|!r.starts_with(p.root())));
        let root=match step(1,&[],root.is_ok(),outside,false,false,0).unwrap() {
            0 => return Ok(after),
            2 => {
                assert_eq!(step(2,&[],true,false,false,false,0).unwrap(),3);
                policy.unwrap().root().to_owned()
            }
            3 => root.unwrap(),
            _ => unreachable!(),
        };
        self.with_cx(|cx| {
            let mut tables=None;
            let mut state=[0;2];
            let mut errors=vec![];
            let mut next=3;
            let mut loaded=None;
            loop {
                next=match next {
                    0 => break,
                    3 => {
                        loaded=crate::sources::load_in(cx,path,&after,&root).ok();
                        step(3,&[],loaded.is_some(),false,false,state[0]!=0,0).unwrap()
                    }
                    4 => {
                        let result=crate::sources::check_source_types(&loaded.take().unwrap().0,tables.clone());
                        let ok=result.is_ok();
                        errors=result.err().unwrap_or_default();
                        step(4,&[],ok,false,false,state[0]!=0,0).unwrap()
                    }
                    5 => {
                        tables=crate::strings::load_in(&root,path,cx.policy.as_mut()).ok().flatten();
                        step(5,&[],tables.is_some(),false,false,state[0]!=0,0).unwrap()
                    }
                    6 => {
                        let mut ids=Vec::new();
                        let mut rows=Vec::new();
                        for e in &errors {
                            let s=e.span;
                            rows.extend([u32::try_from(ids.len()).unwrap(),u32::try_from(e.id.len()).unwrap(),
                                s.source_id,s.line,s.col,s.end_col]);
                            ids.extend_from_slice(e.id.as_bytes());
                        }
                        let mut edits=vec![0;errors.len()*4];
                        let mut order=vec![0;errors.len()];
                        let mut stack=vec![0;after.len()+1];
                        let mut size=after.len().max(128);
                        loop {
                            let mut bytes=vec![0;size];
                            let mut dst=vec![0;size];
                            let n=cli_k::editor::cli_editor_checked(after.as_bytes(),&ids,&rows,&mut state,
                                &mut stack,&mut edits,&mut order,&mut bytes,&mut dst).unwrap();
                            if n== -1 {
                                let next=(size*2).min(u32::MAX as usize);
                                assert!(next>size);
                                size=next;
                                continue;
                            }
                            dst.truncate(usize::try_from(n).unwrap());
                            if state[1]==3 {after=String::from_utf8(dst).unwrap()}
                            break state[1] as i32
                        }
                    }
                    _ => unreachable!(),
                }
            }
        });
        Ok(after)
    }
}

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
        Err(error) if migrated == source => Err(vec![error]),
        Err(error) => Err(vec![original_location(source, &migrated, error)]),
    }
}

impl crate::CompileSession {
    /// Migrate a source using this session's import policy.
    pub fn migrate_path_source(&mut self, path:&std::path::Path, source:&str) -> Result<String, Vec<SyntaxError>> {
        let mut after=migrate_source(source)?;
        let step=cli_k::styles::cli_crate_compile_session_migrate_path_source;
        let classify=cli_k::styles::cli_edits_migration_error;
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
            let mut tried=false;
            let mut errors=vec![];
            let mut next=3;
            let mut loaded=None;
            loop {
                next=match next {
                    0 => break,
                    3 => {
                        loaded=crate::sources::load_in(cx,path,&after,&root).ok();
                        step(3,&[],loaded.is_some(),false,false,tried,0).unwrap()
                    }
                    4 => {
                        let result=crate::sources::check_source_types(&loaded.take().unwrap().0,tables.clone());
                        let ok=result.is_ok();
                        errors=result.err().unwrap_or_default();
                        let missing=errors.iter().any(|e|classify(e.id.as_bytes(),e.span.source_id).unwrap()==1);
                        step(4,&[],ok,false,missing,tried,0).unwrap()
                    }
                    5 => {
                        tried=true;
                        tables=crate::strings::load_in(&root,path,cx.policy.as_mut()).ok().flatten();
                        step(5,&[],tables.is_some(),false,false,tried,0).unwrap()
                    }
                    6 => {
                        let edits=errors.drain(..).filter(|e|classify(e.id.as_bytes(),e.span.source_id).unwrap()==2)
                            .filter_map(|e|crate::edits::record_copy_replacement(&after,e.span)).collect();
                        assert_eq!(step(6,&[],true,false,false,tried,0).unwrap(),7);
                        let n=crate::edits::apply_replacements(&mut after,edits);
                        step(7,&[],true,false,false,tried,n.try_into().unwrap()).unwrap()
                    }
                    _ => unreachable!(),
                }
            }
        });
        Ok(after)
    }
}

fn attr_flags(name:&str)->i32 {
    cli_k::styles::cli_edits_attr(name.as_bytes()).unwrap()
}

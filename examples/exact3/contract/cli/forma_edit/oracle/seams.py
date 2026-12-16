"""Replace provider control only in the disposable Rust comparison tree."""
from stage import *

def install():
    ad=here/'adapter'
    # Keep the library's forbid(unsafe_code). Only the generated FFI is
    # compiled as a separate local crate, with no new registry packages.
    shim=work/'fe-abi'
    shim.mkdir(exist_ok=True)
    (shim/'Cargo.toml').write_text('[package]\nname="fe-abi"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (shim/'lib.rs').write_text('#[path="../tree/contract/cli/src/fe.rs"] pub mod fe;\n')
    p=src.parent/'Cargo.toml'
    p.write_text(p.read_text().replace('[dependencies]','[dependencies]\nfe-abi={path="../../../fe-abi"}',1))
    p=tree/'Cargo.lock'
    s=p.read_text()
    i=s.index('dependencies = [',s.index('name = "contract"\n'))+len('dependencies = [')
    p.write_text(s[:i]+'\n "fe-abi",'+s[i:]+'\n[[package]]\nname = "fe-abi"\nversion = "0.1.0"\n')
    with (src/'lib.rs').open('a') as f:f.write('\nuse fe_abi::fe;\n')
    p=src/'retained.rs'
    s=p.read_text()
    s=s[:s.index('pub(crate) struct RetentionState')]+(ad/'retained.rs').read_text()+s[s.index('fn cleared('):]
    s=s.replace('let state = cx.retention.take()', 'let mut state = cx.retention.take()')
    s=s.replace('    Retained {\n','    let slot=state.step(7,[0,0,0,0]);\n    Retained {\n')
    s=s.replace('kept: state.kept,','kept: if slot==1 {state.kept}else{None},').replace('reused: state.reused,','reused: state.control[7]!=0,',1).replace('stale: state.stale,','stale: state.control[8]!=0,')
    i=s.index('    *kept = match state.reused')
    s=s[:i]+'''    *kept=match state.step(6,[0;4]){0=>state.offered,1=>state.kept,_=>None};
'''+s[s.index('    Check {',i):]
    p.write_text(s.replace('reused: state.reused,','reused: state.control[2]!=0,'))
    p=src/'session.rs'
    s=p.read_text().replace('contract_overlays: BTreeMap<PathBuf, Arc<str>>,','contract_overlays: Vec<(PathBuf,PathBuf,Arc<str>)>,')
    i=s.index('        if canon != raw')
    s=s[:i]+'        self.contract_overlays.push((raw,canon,text));'+s[s.index('\n    }',i):]
    i=s.index('        self.contract_overlays\n            .get(&key)')
    s=s[:i]+'''        let (_,ids)=self.fe_scope(Some((&key,path)));
        self.contract_overlays.get(ids[0] as usize).map(|(_,_,v)|v.as_ref())'''+s[s.index('\n    }',i):]
    s=s.replace('        let mut cx = CompileCx {','''        let (names,ids)=self.fe_scope(None);
        let mut cx = CompileCx {''').replace('contract_overlays: self.contract_overlays.clone(),','''contract_overlays: names.into_iter().zip(&ids[3..]).map(|(p,i)|(p,self.contract_overlays[*i as usize].2.clone())).collect(),''').replace('design_overlay: self.design_overlay.clone(),','''design_overlay: (ids[1]!=u32::MAX).then(||self.design_overlay.clone().unwrap()),''')
    s=s.replace('        self.design_overlay = cx.design_overlay;', '''        let design=if cx.design_overlay.is_some(){0}else{u32::MAX};
        let published=crate::fe::cli_fe_scope_return(0,ids[2],design).unwrap();
        self.design_overlay=match published{1=>cx.design_overlay,4294967296=>None,_=>panic!("invalid K return scope")};''')
    p.write_text(s+(ad/'keys.rs').read_text()+(ad/'scope.rs').read_text())
    p=src/'cx.rs'
    s=p.read_text()
    i=s.index('        let (_, previous)')
    j=s.index('\n    }',i)
    s=s[:i]+'''        let mut result=[0;3];
        let held=self.design_overlay.as_mut().expect("replay holds the current design text");
        let mut aliases=crate::session::FeKeys::default();
        aliases.push(held.0.as_os_str().as_encoded_bytes(),0);
        aliases.push(key.as_os_str().as_encoded_bytes(),1);
        let replay=aliases.resolve(2,true,false)[1];
        assert_eq!(crate::fe::cli_fe_scope(&[],0,0,0,replay,0,&mut result),Ok(3),"replay holds the current design text");
        assert_eq!(result[1],1);
        held.1=text.into();'''+s[j:]
    p.write_text(s)
    p=src/'forma_contract.rs'
    s=p.read_text()
    i=s.index('    let mut packages: Vec<PathBuf>')
    s=s[:i]+'    let mut packages=Vec::<PathBuf>::new();'+s[s.index('\n',i):]
    i=s.index('    // A link back')
    p.write_text(s[:i]+(ad/'graph.rs').read_text()+s[s.index('\n}',i):])
    p=src/'forma_params.rs'
    s=p.read_text().replace('OnceLock<params::Shown>','OnceLock<FeShown>').replace('params::Shown::new(&self.tokens)','FeShown::new(&self.tokens)')
    s=s.replace('..params::folds(&self.tokens, &self.identities, Some(file))','''components:self.identities.clone(),
            list:self.tokens.iter().map(|p|exact_forma::params::Param{
                token:p.token.clone(),full:p.full.clone(),kind:p.param.kind.clone(),default:p.param.default.clone(),
                from_design:crate::fe::cli_fe_fold(p.identity.as_bytes(),file.as_bytes(),p.package.is_some()).unwrap()
            }).collect(),''')
    i=s.index('        Err(e) if e.kind()',s.index('pub(crate) fn params_of_in'))
    s=s[:i]+'''        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return fe_load(app_contract,1,AppParams::default()),
        Err(_)=>return fe_load(app_contract,2,AppParams::default()),
    };
    let Ok(root)=crate::app_root(app_contract) else{return fe_load(app_contract,2,AppParams::default())};
'''+s[s.index('    let dir = app_contract.parent()',i):]
    i=s.index('        Ok((file, sources)) => AppParams {')
    j=s.index('\n}',i)
    body=s[i:j].replace('=> AppParams {','=> fe_load(app_contract,0,AppParams {',1)
    a=body.index('                    !c.anatomy.parts.is_empty()')
    body=body[:a]+'''                    crate::fe::cli_fe_member(c.anatomy.parts.len().try_into().unwrap(),c.params.identity.is_some(),
                        c.params.identity.as_ref().is_some_and(|id|file.library.contains(id))).unwrap()
'''+body[body.index('                })',a):]
    body=body.replace('        },\n        // Its packages','        }),\n        // Its packages').replace('Err(_) => AppParams {','Err(_) => fe_load(app_contract,3,AppParams {').replace('            failed: true,','').replace('        },\n    }','        }),\n    }')
    p.write_text(s[:i]+body+s[j:]+(ad/'app.rs').read_text())
    # Direct compilation and retained checks in the integration fixtures
    # must enter the same overlay and cache scope as the server.
    p=src/'lib.rs'
    s=p.read_text()
    for name,args in [('compile_path','path'),('compile_path_all','path, mapped')]:
        before='    let mut cx = cx::CompileCx::empty();\n    '+name+'_in(&mut cx, '+args+')'
        assert s.count(before)==1
        s=s.replace(before,'    CompileSession::new().'+name+'('+args+')')
    p.write_text(s)
    p=src/'retained.rs'
    s=p.read_text()
    for name,args in [('retention_build','path, offered'),('check_path_reusing','path, kept, stop')]:
        before='    let mut cx = CompileCx::empty();\n    '+name+'_in(&mut cx, '+args+')'
        assert s.count(before)==1
        s=s.replace(before,'    crate::CompileSession::new().'+name+'('+args+')')
    p.write_text(s)
    # The snapshot entry must consume the supplied root bytes even when
    # the path on disk has moved since the watcher observed them.
    p=src/'lib.rs'
    s=p.read_text()
    i=s.index('    compile_path_output(path, src, mapped)',s.index('pub fn compile_path_source_all('))
    p.write_text(s[:i]+'''    CompileSession::new().with_cx(|cx|compile_path_output_in(cx,path,src,mapped))'''+s[s.index('\n}',i):])
    # The direct set-param build returns warnings alongside the plan.
    # Use its supplied surface mode, preserving the compiler's warning order.
    s=p.read_text()
    before='    let mut cx = cx::CompileCx::empty();\n    compile_path_all_warned_in(&mut cx, path, mapped, surfaces)'
    assert s.count(before)==1
    p.write_text(s.replace(before,'    CompileSession::new().with_cx(|cx|compile_path_all_warned_in(cx,path,mapped,surfaces))'))

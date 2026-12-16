from pathlib import Path as P
import shutil
here=P(__file__).parent
def body(s,signature,replacement):
    i=s.index(signature)
    a=s.index('{',i)
    b=s.index('\n}',a)
    return s[:a+1]+'\n    '+replacement+s[b:]
def instrument(work,probe=False):
    text=(work/'abi/view.rs').read_text()
    hooks={
        'cli_fv_temp_name': ('0','out_ret=!out_ret;'),
        'cli_fv_asset_plan': ('28',"dst[0]=b'0';out_ret=1;"),
        'cli_fv_tuples': ('27',"let val=if out_ret==2{b\"[0]\".as_slice()}else{b\"[]\".as_slice()};dst[..val.len()].copy_from_slice(val);out_ret=val.len() as i64;"),
        'cli_fv_icon_query': ('op',"dst[0]=b'0';out_ret=1;"),
        'cli_fv_relocate': ('31',"dst[0]=b'0';out_ret=1;"),
        'cli_fv_write': ('op',"dst[0]=if out_ret==1 && dst[0]==b'0'{b'1'}else{b'0'};out_ret=1;"),
        'cli_fv_scale_index': ('u32::MAX-1','out_ret^=1;'),
        'forma_parse': ('u32::MAX','out_ret=1u64<<32;')
    }
    for entry,(op,fault) in hooks.items():
        if not probe and entry in ('forma_parse','cli_fv_scale_index'):continue
        a=text.index('pub fn '+entry+'(')
        line=text.index('    Ok(out_ret)',a)
        obs='if crate::probe::returned('+op+'){'+fault+'}' if probe else 'crate::fv::observe('+op+');'
        if entry in ('cli_fv_relocate','cli_fv_icon_query','cli_fv_write','cli_fv_tuples','cli_fv_asset_plan'):obs='if out_ret>0{'+obs+'}'
        if entry=='forma_parse':obs='if out_ret>>32<2{'+obs+'}'
        text=text[:line]+'    '+obs+'\n'+text[line:]
    return text

def install(src,work):
    import design
    design.install(src.parents[2],work)
    shutil.copyfile('relocation/adapter.rs',src/'location_adapter.rs')
    shutil.copyfile('uses/adapter.rs',src/'use_adapter.rs')
    shutil.copyfile('assets/adapter.rs',src/'asset_adapter.rs')
    shutil.copyfile(here/'tuple_adapter.rs',src/'tuple_adapter.rs')
    shutil.copyfile(here/'answers.rs',src/'forma_answers.rs')
    shutil.copyfile(here/'fv.rs',src/'fv.rs')
    (src/'fv_bindings.rs').write_text(instrument(work))
    main=src/'main.rs'
    main.write_text(main.read_text()+'\nmod location_adapter;\nmod use_adapter;\nmod asset_adapter;\nmod tuple_adapter;\nmod fv;\nmod fv_bindings;\n')
    (src.parent/'build.rs').write_text('''fn main(){
    println!("cargo:rustc-link-search=native={}",std::env::var("FV_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=view");
}
''')
    path=src/'forma_packages.rs'
    s=path.read_text()
    s=body(s,'fn listed(', 'crate::fv::listings(app).write(5,0)')
    s=body(s,'fn packaged(','''let value=crate::fv::listings(app).write(6,paths as u64);
    if !value.is_null(){out["packages"]=value}''')
    s=body(s,'fn about(','''let v=crate::fv::owners(app,design,file,name).write(7,0);
    (!v.is_null()).then_some(v)''')
    s=body(s,'fn package_value(','''let v=crate::fv::owners(app,design,"",name).write(8,0);
    (!v.is_null()).then_some(v)''')
    s=body(s,'fn fields(','''let design=snap.iter().find(|(f,..)|f==file).map_or("",|(_,text,_)|text.as_str());
    crate::fv::extend(out,crate::fv::owners(app,design,file,name).write(10,own as u64));''')
    s=body(s,'fn mark(','''for row in rows{
        if let Some(name)=row["name"].as_str(){
            let fields=crate::fv::owners(app,design,file,name).write(9,0);
            crate::fv::extend(row,fields);
        }
    }''')
    path.write_text(s)
    path=src/'forma_explain.rs'
    s=body(path.read_text(),'fn param(', 'crate::fv::param_loan(dir,design,p,app,snap).write(11,0)')
    s=body(s,'fn draws(', 'crate::fv::draw_loan(dir,app,icon).write(12,0)')
    path.write_text(s)
    path=src/'forma_base.rs'
    s=body(path.read_text(),'fn row(','''let v=crate::fv::base_loan(name,file,design).write(14,0);
    (!v.is_null()).then_some(v)''')
    s=body(s,'fn columns_of(','''let mut loan=crate::fv::Loan::default();
    loan.text(text);
    let v=loan.write(13,0);
    (!v.is_null()).then_some(v)''')
    path.write_text(s)
    s=body(s,'fn branch_of(','''crate::fv::branch_loan(t,axes).write(15,tuple as u64).as_u64().map(|i|i as usize)''')
    s=body(s,'fn bases_of(','''let names=crate::fv::base_reads(folding,name).write(16,0);
    names.as_array().unwrap().iter().map(|n|n.as_str().unwrap().to_owned()).collect()''')
    s=body(s,'fn bases_by_tuple(', 'crate::tuple_adapter::by_tuple(folding,name)')
    path.write_text(s)
    a=s.index('        let meta =')
    b=s.index('        // What each token',a)
    s=s[:a]+'        let meta=crate::fv::meta_loan(&folding).write(19,0);\n'+s[b:]
    key='"meta": {"dials": dials, "tokens": tokens}'
    assert key in s
    s=s.replace(key,'"meta": meta')
    a=s.index('        // Refused whole, before any fold.')
    b=s.index('        let app = self.app_params();',a)
    s=s[:a]+'''        let error=crate::fv::admission(request.get("token").is_some(),asked).write(17,0);
        if !error.is_null(){return Err(error)}
        let names=asked.as_array().unwrap().iter().map(|v|v.as_str().unwrap()).collect::<Vec<_>>();
'''+s[b:]
    a=s.index('            if bytes > RESOLVE_BYTES')
    b=s.index('            answers.push(answer);',a)
    s=s[:a]+'''            let error=crate::fv::Loan::default().write(17,bytes as u64);
            if !error.is_null(){return Err(error)}
'''+s[b:]
    a=s.index('        let whens: Vec<Value> = declared')
    b=s.index('        // A param (D15)',a)
    s=s[:a]+'''        let mut out=crate::fv::explain_loan(&name,token,declared,files_json(&snap),columns).write(18,0);
'''+s[b:]
    path.write_text(s)
    path=src/'forma_packages.rs'
    s=body(path.read_text(),'fn ops(','''let decisions=crate::fv::op_loan(ops,app,design_file,design).write(20,restoring as u64);
    for (j,(file,op)) in ops.iter_mut().enumerate(){
        if let Some(dir)=dir{read_only(app,dir,std::iter::once(file.as_str()))?;}
        let decision=&decisions.as_array().unwrap()[j];
        if decision.get("message").is_some(){return Err(decision.clone())}
        if let Some(kind)=decision.get("kind"){
            let Op::SetToken{name,value,comment,..}=op else {unreachable!()};
            *op=Op::AddToken{name:name.clone(),kind:kind.as_str().map(str::to_owned),
                value:value.clone(),meta:vec![],whens:vec![],comment:comment.clone(),before:None};
        }
    }
    Ok(())''')
    path.write_text(s)
    path=src/'forma_explain.rs'
    s=body(path.read_text(),'fn icon(','''let picked=crate::use_adapter::lookup(name,folding.icons.iter().map(|i|i.name.as_str()),app.tokens.iter().map(|p|p.token.as_str())).write(29,0);
    let icon=&folding.icons[picked[0].as_u64()? as usize];
    let declared=picked[1].as_u64().map(|i|&app.tokens[i as usize]).map(|p|(p,self::param(dir,design,p,app,snap)));
    Some(crate::fv::icon_loan(design,app,snap,folding,icon,draws(dir,app,icon),declared).write(21,0))''')
    a=s.index('    let parsed =',s.index('fn icon_uses('))
    b=s.index('    let (plan, map)',a)
    s=s[:a]+'''    let values=crate::fv::icons_loan(design,app,snap,name).write(22,0);
    let (reads,params,aliases,token):(Vec<(String,Option<String>)>,Vec<(String,String,String,Option<String>)>,Value,String)
        =serde_json::from_value(values).unwrap();
'''+s[b:]
    a=s.index('    let aliases: Vec<&str>')
    b=s.index('\n}',a)
    s=s[:a]+'''    Ok(crate::use_adapter::sites(&token,aliases,files_json(snap),map["digest"].clone(),json!(sites)).write(30,0))'''+s[b:]
    for phase in [1,2,3]:
        a=s.index('.map_err(|e| json!(',s.index('    let (plan, map)'))
        b=s.index('?;',a)
        msg=['','&e.message','&e.to_string()','&e.to_string()'][phase]
        s=s[:a]+f'.map_err(|e| crate::use_adapter::error({msg}).write(30,{phase}))'+s[b:]
    path.write_text(s)
    path=src/'forma_base.rs'
    s=body(path.read_text(),'fn shadow_columns_of(','''let value=crate::fv::shadow_loan(&s.list).write(23,0);
    (!value.is_null()).then_some(value)''')
    s=body(s,'fn one_shadow_columns(','''let value=crate::fv::shadow_loan(std::slice::from_ref(one)).write(23,1);
    (!value.is_null()).then_some(value)''')
    path.write_text(s)
    a=s.index('        let pairs: serde_json::Map')
    b=s.index('        let file = optional',a)
    path.write_text(s[:a]+'        let pairs=crate::fv::pair_loan(&folding,&self.vocab).write(24,0);\n'+s[b:])
    path=src/'forma_packages.rs'
    s=path.read_text()
    s=body(s,'fn assets(', 'crate::asset_adapter::assets(app,out,graph)')
    a=s.index('fn assets_under(')
    b=s.index('\n}',a)+2
    s=s[:a]+s[b:]
    a=s.index('    for list in [&mut roots')
    b=s.index('    // Each install path',a)
    s=s[:a]+s[b:]
    a=s.index('    installs.sort();')
    b=s.index('\n}',a)
    path.write_text(s[:a]+'    crate::fv::watch_loan([&installs,&links,&roots]).write(25,0)'+s[b:])

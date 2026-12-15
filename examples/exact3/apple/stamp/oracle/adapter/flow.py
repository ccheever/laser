"""Split the remaining typed Rust operations at their K request boundaries."""
def stamp_flow(s):
    s=s.replace('let vector_data = if has_svg {','let mode=crate::ast::ast_vector_mode(has_svg,verified.template.engine.as_bytes()).unwrap();\n    let vector_data = if mode==2 {')
    s=s.replace('} else if verified.template.engine == "interim" {','} else if mode==1 {')
    s=s.replace('if !src.to_ascii_lowercase().ends_with(".png") {','if !crate::ast::ast_png(src.as_bytes()).unwrap() {')
    s=s.replace('if signer.is_some() && executable_bytes > verified.template.host_bytes {','let charge=crate::ast::ast_charge(signer.is_some(),executable_bytes,verified.template.host_bytes).unwrap();\n    if charge!=0 {')
    s=s.replace('executable_bytes - verified.template.host_bytes,','charge,')
    s=s.replace('if rel != verified.template.executable_name {\n            ledger.insert(format!("resource:{rel}"), bytes);','''let mut key=vec![0;9+rel.len()];
        let n=crate::ast::ast_resource(rel.as_bytes(),verified.template.executable_name.as_bytes(),&mut key).unwrap();
        if n>0 {
            key.truncate(n as usize);
            ledger.insert(String::from_utf8(key).unwrap(),bytes);''')
    s=s.replace('if let Some(stacks_json) = crate::plist::serialize_custom_font_stacks(&compiled.plan) {','''let stacks=crate::plist::serialize_custom_font_stacks(&compiled.plan);
    let flags=crate::ast::ast_bundle(verified.template.engine.as_bytes(),!vector_data.is_empty(),
        req.app_dir.join("assets").is_dir(),stacks.is_some()).unwrap();
    if flags&8!=0 {
        let stacks_json=stacks.unwrap();''')
    s=s.replace('if !vector_data.is_empty() || verified.template.engine == "interim" {','if flags&1!=0 {')
    s=s.replace('if verified.template.engine == "interim" {','if flags&2!=0 {')
    s=s.replace('if req.app_dir.join("assets").is_dir() {','if flags&4!=0 {')
    s=s.replace('    pairs.sort();','''    pairs=crate::fs_confined::ordered(pairs,|pair|{
        let mut bytes=vec![];
        for s in [&pair.0,&pair.1] {
            for b in s.bytes() { bytes.extend([1,b]); }
            bytes.push(0);
        }
        bytes
    });''')
    stages=['    on_step(StepEvent::start("'+x+'"));' for x in ['verify-host','compile','vectors','bundle-assembly']]
    markers=stages+['    if let Some(sign) = signer {','    let executable_path = bundle_path.join(&verified.template.executable_name);\n    let executable_bytes','    output.publish(req.out_dir)?;', '\n}\n\nfn copy_dev_png_icons(']
    offsets=[s.index(key) for key in markers]
    verify,compile_app,vectors,assembly,sign,account,finish=[s[i:j] for i,j in zip(offsets,offsets[1:])]
    sign=sign.replace(markers[4],'    let sign=signer.unwrap();').rstrip()[:-1]
    assembly=assembly.replace('let output = crate::publication::Staged::new(req.out_dir)?;', '''staged=Some(crate::publication::Staged::new(req.out_dir)?);
    let output=staged.as_ref().unwrap();''')
    account=account.replace('\n        steps,','\n        steps: std::mem::take(&mut steps),')
    finish=finish.replace(markers[6],'').replace('Ok(StampResult {','finished=Some(StampResult {').rstrip()+';'
    return s[:offsets[0]]+'''
    let mut host=None;
    let mut app=None;
    let mut catalogue=None;
    let mut staged=None;
    let mut package=None;
    let mut finished=None;
    let mut failure=None;
    let mut next=crate::ast::ast_step(0,true,signer.is_some()).unwrap();
    loop {
        match next {
            8=>return Ok(finished.unwrap()),
            9=>return Err(failure.unwrap()),
            10=>{
                drop(staged.take());
                next=crate::ast::ast_step(10,true,signer.is_some()).unwrap();
                continue
            },
            _=>()
        }
        let result=(|| -> Result<(),StampError>{
            match next {
                1=>{
'''+verify+'''
                    host=Some(verified);
                },
                2=>{
                    let verified=host.as_ref().unwrap();
'''+compile_app+'''
                    app=Some(compiled);
                },
                3=>{
                    let verified=host.as_ref().unwrap();
                    let compiled=app.as_ref().unwrap();
'''+vectors+'''
                    catalogue=Some(vector_data);
                },
                4=>{
                    let verified=host.as_ref().unwrap();
                    let compiled=app.take().unwrap();
                    let vector_data=catalogue.take().unwrap();
'''+assembly+'''
                    package=Some((bundle_name,bundle_path,plist_opts,cohort,entitlements_path,compiled.classification));
                },
                5=>{
                    let (_,bundle_path,_,_,entitlements_path,_)=package.as_ref().unwrap();
'''+sign+'''
                },
                6=>{
                    let output=staged.as_ref().unwrap();
                    let verified=host.take().unwrap();
                    let (bundle_name,bundle_path,plist_opts,cohort,_,classification)=package.take().unwrap();
'''+(account+finish).replace('compiled.classification','classification')+'''
                },
                7=>staged.take().unwrap().publish(req.out_dir)?,
                _=>unreachable!()
            }
            Ok(())
        })();
        next=crate::ast::ast_step(next,result.is_ok(),signer.is_some()).unwrap();
        if let Err(err)=result {failure=Some(err);}
    }
'''+s[offsets[-1]:]

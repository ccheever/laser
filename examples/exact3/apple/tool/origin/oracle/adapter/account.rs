use super::origin_k as k;

fn facts(plan:&exact_plan::Plan)->u32 {
    use crate::selection;
    use exact_plan::EventKind;
    let loans=[
        swift_hooks::needs_gesture_bridge(plan),swift_hooks::plan_uses_gesture_commits(plan),
        selection::native(plan,"Image"),selection::native(plan,"Svg"),selection::alerts(plan),
        exact_core_plan::dialog_commands_required(plan),exact_core_plan::back_guards_required(plan),
        selection::field_submit(plan),selection::separator_keys(plan),selection::field_handles(plan,EventKind::Key),
        selection::field_completion(plan),selection::field_policy(plan),
    ].map(u8::from);
    let events=plan.handlers.iter().map(|h|h.event as u8).collect::<Vec<_>>();
    k::at_origin_facts(&loans,&events,EventKind::Hover as u8).unwrap()
}

pub(super) fn record(auth:&contract::AuthManifest,kept:&[String])->std::result::Result<String,String>{
    let fields=[&auth.issuer,&auth.authorization_endpoint,&auth.token_endpoint,
                &auth.client_id,&auth.callback,&auth.secret].into_iter().chain(&auth.scopes).chain(kept);
    let size=fields.clone().fold(0usize,|n,s|n.saturating_add(s.len()));
    let slots=7+auth.scopes.len()+kept.len();
    if size.saturating_add(auth.secret.len()).saturating_add(slots)>65536 {
        return fragmented(auth,kept,16384)
    }
    let mut cuts=Vec::with_capacity(slots);
    let mut data=Vec::with_capacity(size);
    cuts.push(0);
    for value in fields {
        data.extend_from_slice(value.as_bytes());
        cuts.push(u32::try_from(data.len()).unwrap());
    }
    // At most one separator per cut and one repetition of the auth name.
    let bound=data.len().checked_add(auth.secret.len()).unwrap().checked_add(cuts.len()).unwrap();
    let mut result=vec![0;bound.min(u32::MAX as usize)];
    let n=k::at_origin_record(&data,&cuts,auth.scopes.len().try_into().unwrap(),&mut result).unwrap();
    if n == -9223372036854775806 {
        return Err(k::text(|b|k::at_origin_account_message(6,0,b"",b"",b)));
    }
    assert!(n>=0 && n as usize<=result.len());
    result.truncate(n as usize);
    Ok(String::from_utf8(result).unwrap())
}

// Lend character-aligned pieces. Keep comparison loans at matching byte
// offsets. K chooses separators and whether to commit or roll back a field.
fn fragmented(auth:&contract::AuthManifest,kept:&[String],width:usize)->std::result::Result<String,String>{
    let fields=[&auth.issuer,&auth.authorization_endpoint,&auth.token_endpoint,
                &auth.client_id,&auth.callback,&auth.secret].into_iter()
        .chain(&auth.scopes).chain(std::iter::once(&auth.secret)).chain(kept);
    let mut output=Vec::new();
    let mut previous=&auth.secret;
    let mut same=[0;2];
    for (index,value) in fields.enumerate(){
        let mark=output.len();
        let mut offset=0;
        loop {
            let end=value.floor_char_boundary((offset+width).min(value.len()));
            let data=&value.as_bytes()[offset..end];
            let aligned=|s:&String|offset.min(s.len())..end.min(s.len());
            let start=output.len();
            output.resize(start+data.len()+2,0);
            let n=k::at_origin_fragment(index as u64,auth.scopes.len() as u64,offset as u64,
                value.len() as u64,auth.secret.len() as u64,previous.len() as u64,data,
                &auth.secret.as_bytes()[aligned(&auth.secret)],&previous.as_bytes()[aligned(previous)],
                &mut same,&mut output[start..]).unwrap();
            match n {
                -1=>{output.truncate(mark);break},
                -2=>{
                    let mut buf=[0;128];
                    let n=k::at_origin_account_message(6,0,b"",b"",&mut buf).unwrap();
                    return Err(String::from_utf8(buf[..n as usize].to_vec()).unwrap());
                }
                n if n>=0=>output.truncate(start+n as usize),
                _=>unreachable!(),
            }
            if end==value.len(){previous=value;break}
            offset=end;
        }
    }
    Ok(String::from_utf8(output).unwrap())
}

#[cfg(test)]
pub(super) fn unsupported(plan:&exact_plan::Plan)->Vec<&'static str>{
    let mask=k::at_origin_unsupported(facts(plan),false).unwrap();
    let labels=ORIGIN_LABELS;
    let mut rows=[0u8;11];
    let n=k::at_origin_lacking(mask|0x80000000,&mut rows).unwrap();
    rows[..n as usize].iter().map(|&i|labels[i as usize]).collect()
}

#[cfg(test)]
pub(super) fn select(manifest:std::result::Result<contract::Manifest,String>, kept:&[String], plan:&CollectionPlan)
    ->std::result::Result<Option<String>,String>{ select_in(manifest,kept,plan,false) }

pub(super) fn select_in(manifest:std::result::Result<contract::Manifest,String>, kept:&[String], plan:&CollectionPlan, ibc:bool)
    ->std::result::Result<Option<String>,String>{
    let partition=plan.account_partition().is_some();
    if k::at_origin_select_in(partition,0,0).unwrap()==0{return Ok(None)}
    let (status,auth,why)=match manifest {
        Err(e)=>(1,None,e),
        Ok(m)=>match m.auth(){
            Err(e)=>(2,None,e),Ok(None)=>(3,None,String::new()),Ok(Some(a))=>(0,Some(a),String::new()),
        }
    };
    let mask=if auth.is_some(){k::at_origin_unsupported(facts(plan.plan()),ibc).unwrap()}else{0};
    let code=k::at_origin_select_in(partition,status,mask).unwrap();
    match code {
        1=>record(&auth.unwrap(),kept).map(Some),
        _=>Err(k::text(|b|k::at_origin_account_message(code,mask,plan.declaration().name.as_bytes(),why.as_bytes(),b))),
    }
}

pub fn selected(dir:&Path)->std::result::Result<Option<String>,String>{
    let mut compiled=None;
    let mut kept=Vec::new();
    let mut manifest=None;
    let mut carrier=false;
    let mut state=0;
    let mut code=0;
    let mut failure=None;
    loop {
        state=k::at_selected(state,code).unwrap();
        match state {
            0=>return Ok(None),
            1=>match contract::compile_path_ported_for_target(&dir.join("app.contract"),"ios"){
                Err(e)=>{failure=Some(e);code=2;},
                Ok(contract::PortCompiled::Ordinary(..))=>code=0,
                Ok(contract::PortCompiled::Collection(c))=>{compiled=Some(c);code=1;}
            },
            6=>return Err(format!("{:?}",failure.unwrap())),
            2=>kept=contract::kept_secret_names(dir),
            3=>manifest=Some(contract::Manifest::read(dir)),
            4=>carrier=dir.join("app.ibc").is_file(),
            5=>return select_in(manifest.unwrap(),&kept,&compiled.unwrap().plan,carrier),
            _=>unreachable!(),
        }
    }
}

pub(super) fn archive(target:&str)->Result<PathBuf>{delivery::build_archive(&root(),target,&k::asset(8))}
pub(super) fn link(args:&mut Vec<String>,auth:bool,origin:Option<&origin::Origin>,simulator:bool)->Result<()>{
    let argv=k::words(k::text(|b|k::at_origin_auth_link(origin.is_some_and(|o|o.account.is_some()),b)));
    if argv.is_empty(){return super::auth::link(args,auth,simulator)}
    args.extend(argv);
    Ok(())
}
pub(super) fn transport(enabled:bool, origin:Option<&origin::Origin>)->bool{
    k::at_origin_transport(enabled,origin.is_some_and(|o|o.account.is_some())).unwrap()
}

pub(super) fn entitle(args:&mut Vec<String>,bundle:&Path,id:&str)->Result<()>{
    let parent=bundle.parent();
    let mut op=k::at_origin_entitle(0,id.as_bytes(),parent.is_some(),false).unwrap();
    if op!=1{return Err(k::text(|b|k::at_origin_entitlement(op,id.as_bytes(),b"",b"",b)).into())}
    let file=|part|parent.unwrap().join(k::text(|b|k::at_origin_entitlement(part,id.as_bytes(),b"",b"",b)));
    let (xml,der)=(file(7),file(8));
    let part=|op|k::text(|b|k::at_origin_entitlement(op,id.as_bytes(),xml.to_string_lossy().as_bytes(),der.to_string_lossy().as_bytes(),b));
    loop {
        let result:Result<()>=match op {
            1=>fs::write(&xml,part(op)).map_err(|e|k::text(|b|
                k::at_origin_entitlement(6,b"",xml.to_string_lossy().as_bytes(),e.to_string().as_bytes(),b)).into()),
            2=>{let parts=k::words(part(op));run(&parts[0],&parts[1..]).map(drop)},
            3=>{args.extend(k::words(part(op)));return Ok(())},
            _=>unreachable!(),
        };
        op=k::at_origin_entitle(op,id.as_bytes(),true,result.is_err()).unwrap();
        result?;
    }
}

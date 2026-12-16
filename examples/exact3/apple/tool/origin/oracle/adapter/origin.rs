use super::origin_k as k;

pub(super) fn compile_for_build_in(session:Option<&mut contract::CompileSession>,source:&Path,target:Target<'_>,qualify:bool,
    compiler_error:impl Fn(Vec<CompileError>)->Failure)->Result<((Plan, SourceMap),Option<Origin>)>{
    let cached=session.is_some();
    let op=k::at_origin_compile(0,cached,false,false).unwrap();
    let compiled=match op {
        1=>contract::compile_path_ported_for_target(source,"ios"),
        2=>session.unwrap().compile_path_ported_for_target(source,"ios"),
        _=>unreachable!(),
    };
    let coll=matches!(compiled,Ok(PortCompiled::Collection(_)));
    match k::at_origin_compile(op,cached,coll,compiled.is_err()).unwrap() {
        5=>return Err(compiler_error(compiled.err().unwrap())),
        3=>(),_=>unreachable!(),
    }
    let compiled=compiled.unwrap();
    let (plan,map)=match &compiled{
        PortCompiled::Ordinary(plan,map)=>(plan,map),
        PortCompiled::Collection(c)=>(c.plan.plan(),&c.map),
    };
    let validated=contract::check_plan_target(plan,"ios",Some(map),source);
    match (k::at_origin_compile(3,cached,coll,validated.is_err()).unwrap(),compiled){
        (5,_)=>Err(compiler_error(validated.unwrap_err())),
        (0,PortCompiled::Ordinary(p,m))=>Ok(((p,m),None)),
        (4,PortCompiled::Collection(c))=>select_collection(source,target,c,qualify).map(|(pm,o)|(pm,Some(o))),
        _=>unreachable!(),
    }
}

pub fn admit_ios_collection(source:&Path, compiled:CompiledCollection)->Result<(Plan, SourceMap)> {
    let app=source.parent().unwrap_or(Path::new("."));
    select_collection(source,Target::Standalone(app,false),compiled,false).map(|(p,_)|p)
}

fn select_collection(source:&Path,target:Target<'_>,compiled:CompiledCollection,qualify:bool)->Result<((Plan,SourceMap),Origin)>{
    let app=source.parent().unwrap_or(Path::new("."));
    let account=super::account_origin::select_in(contract::Manifest::read(app),&contract::kept_secret_names(app),&compiled.plan,app.join("app.ibc").is_file());
    let decision=k::at_admit_ios_collection(account.is_err(),matches!(account,Ok(Some(_))),qualify,0).unwrap();
    if decision==7{
        return Err(refusal(source,collection_declaration_range(&compiled.map),7,0,"",&account.unwrap_err()))
    }
    Origin::select_with_account(source,target,compiled,collection_declaration_range,account.unwrap(),decision)
}

impl Origin {
    pub(super) fn view_prefix(&self)->&'static str{
        let name=k::text(|b|k::at_origin_view_prefix(self.account.is_some(),b));
        ["exact_account_view_","exact_origin_view_"].into_iter().find(|s|*s==name).unwrap()
    }

    pub(super) fn select(source:&Path,target:Target<'_>,compiled:CompiledCollection,locate:impl FnOnce(&SourceMap)->Option<Range>)->Result<((Plan,SourceMap),Self)>{
        Self::select_with_account(source,target,compiled,locate,None,0)
    }

    fn select_with_account(source:&Path,target:Target<'_>,compiled:CompiledCollection,locate:impl FnOnce(&SourceMap)->Option<Range>,
        account:Option<String>,admission:u32)->Result<((Plan,SourceMap),Self)>{
        let d=compiled.plan.declaration();
        let range=locate(&compiled.map);
        let tag=match target{Target::Standalone(..)=>0,Target::Resident=>1,Target::Core=>2};
        let auth=d.authority as u32;
        let mut code=k::at_origin_select(tag,auth,false).unwrap();
        if code==0 {
            let Target::Standalone(app,only)=target else{unreachable!()};
            code=k::at_origin_select(tag,auth,crate::selection::app_drawers_requested(compiled.plan.plan(),app,only)).unwrap();
        }
        if code!=0{return Err(refusal(source,range,code,auth,&d.name,""))}
        let collection=OriginCollection::for_envelope(&compiled.envelope);
        let kind=collection.as_ref().map_or(u32::MAX,|c|*c as u32);
        let mut c=k::AtOriginCollection{tag:u32::MAX,payload:u32::MAX};
        let mut o=k::AtOrigin{envelope:u32::MAX,range:u32::MAX,collection:u32::MAX,account:u32::MAX};
        let result=k::at_origin_publish(0,range.as_ref().map_or(u32::MAX,|_|0),kind,
            account.as_ref().map_or(u32::MAX,|_|0),admission,&mut c,&mut o).unwrap();
        match result {
            0=>(),
            8=>return Err(refusal(source,range,8,auth,"",&collection.err().unwrap().to_string())),
            code=>return Err(refusal(source,range,code,auth,"","")),
        }
        let account=account.into_iter().nth(o.account as usize);
        let collection=[OriginCollection::Flat,OriginCollection::Projected,OriginCollection::Notebook][c.tag as usize];
        let envelope=[compiled.envelope].into_iter().nth(o.envelope as usize).unwrap();
        let range=range.into_iter().nth(o.range as usize);
        Ok(((compiled.plan.plan().clone(),compiled.map),Self{envelope,range,collection,account}))
    }

    pub(super) fn window_refusal(self,source:&Path)->Failure{
        refusal(source,self.range,6,0,"","")
    }
}

pub fn collection_declaration_range(map:&SourceMap)->Option<Range>{
    let (file,text,span)=map.collection_source()?;
    let pair=if text.len()==u32::MAX as usize{
        let mut bounds=[0;2];
        if k::cli_span_byte_range(text.as_bytes(),span.line,span.col,span.end_col,&mut bounds).unwrap()!=1{return None}
        u64::from(bounds[0]) | (u64::from(bounds[1])<<32)
    }else{
        let pair=k::at_origin_range(text.as_bytes(),span.line,span.col,span.end_col).unwrap();
        if pair==u64::MAX{return None}
        pair
    };
    Some(Range{file:file.to_string_lossy().into_owned(),start:pair as u32 as usize,end:(pair>>32)as usize,
        line:span.line as usize,column:span.col as usize})
}

fn refusal(source:&Path,range:Option<Range>,code:u32,auth:u32,name:&str,why:&str)->Failure{
    let message=k::text(|b|k::at_origin_message(code,auth,range.is_some(),source.to_string_lossy().as_bytes(),name.as_bytes(),why.as_bytes(),b));
    if code==2{return message.into()}
    let d=Diagnostic::new(crate::failure::CHECK_FAILED,message).lost(k::asset(11))
        .fix(Fix::command(k::asset(12),Applicability::None,std::env::args()));
    Failure::Findings(vec![match range{Some(r)=>d.range(r),None=>d}])
}

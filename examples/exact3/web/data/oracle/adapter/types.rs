fn message(status:u32,reason:&str)->String {
    let mut dst=vec![0;reason.len()+128];
    let n=k::web_data_type_message(status,reason.as_bytes(),&mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

pub(crate) fn check(
    plan:&exact_plan::Plan,
    map:&contract::SourceMap,
    inputs:&Inputs,
)->Result<Option<Diagnostic>,Box<Diagnostic>> {
    let tools=Tools::resolve();
    if k::web_data_types_check(tools.is_ok(),false,false,false).unwrap()==1 {
        let reason=tools.err().unwrap().to_string();
        return Ok(Some(Diagnostic::new(SKIPPED,message(1,&reason))))
    }
    let declarations=map.publication_declarations(plan,true,false);
    let status=k::web_data_types_check(true,declarations.is_ok(),
        matches!(declarations,Ok(Some(_))),false).unwrap();
    if status==2 || status==3 {
        let reason=declarations.err().unwrap_or_default();
        return Err(Box::new(crate::diagnostic::refusal(crate::diagnostic::INPUT,message(status,&reason),"Check the Contract sources")))
    }
    let declarations=declarations.unwrap().unwrap();
    let plan=declarations.widget_sources.as_ref().unwrap_or(plan);
    let names=plan.sources.iter().map(|s|plan.str(s.name)).filter(|n|app_source(plan,n)).map(str::to_owned).collect::<Vec<_>>();
    let result=check_collected(&tools.unwrap(),inputs,&declarations.text,&names);
    if k::web_data_types_check(true,true,true,result.is_ok()).unwrap()==0 {return Ok(None)}
    let error=result.err().unwrap();
    let mut diagnostic=Diagnostic::new(Id{name:error.code,title:"The app.ts module failed TypeScript checking",
        class:Class::Finding,severity:Severity::Error},message(4,&error.message));
    if let Some(at)=error.location {
        let path=at.file.to_string_lossy();
        let mut file=vec![0;path.len()];
        let n=k::web_data_file(path.as_bytes(),&mut file).unwrap();
        assert_eq!(n,file.len() as i64);
        let name=String::from_utf8(file).unwrap();
        if let Some(bytes)=inputs.get(&name) {
            let mut loc=[0;3];
            if k::web_data_location(bytes,at.line,at.col,&mut loc).unwrap()==0 {
                diagnostic.range=Some(Range{file:name,start:loc[0] as usize,end:loc[0] as usize,
                    line:loc[1] as usize,column:loc[2] as usize});
            }
        }
    }
    Err(Box::new(diagnostic))
}

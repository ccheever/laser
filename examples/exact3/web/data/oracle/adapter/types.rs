fn message(status:u32,reason:&str)->String {
    let mut dst=vec![0;reason.len()+128];
    let n=k::web_data_type_message(status,reason.as_bytes(),&mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

fn type_report(status:u32,code:&str,text:&str,range:Option<Range>)->Diagnostic {
    let position=range.map(|r|serde_json::to_vec(&r).unwrap()).unwrap_or_default();
    super::data_diagnostic(|nodes,pool,a,b,fix,dst|
        k::web_data_type_report(status,code.as_bytes(),text.as_bytes(),&position,
            nodes,pool,a,b,fix,dst).unwrap())
}

pub(crate) fn check(
    plan:&exact_plan::Plan,
    map:&contract::SourceMap,
    inputs:&Inputs,
)->Result<Option<Diagnostic>,Box<Diagnostic>> {
    let mut job=super::DataJob::new(1);
    let tools=Tools::resolve();
    let next=job.complete(tools.is_ok());
    if next==11 {
        let status=k::web_data_types_check(tools.is_ok(),false,false,false).unwrap();
        let reason=tools.err().unwrap().to_string();
        return Ok(Some(type_report(status,"",&message(status,&reason),None)))
    }
    assert_eq!(next,2);
    let declarations=map.publication_declarations(plan,true,false);
    let status=k::web_data_types_check(true,declarations.is_ok(),
        matches!(declarations,Ok(Some(_))),false).unwrap();
    if job.complete(status==4)==11 {
        let reason=declarations.err().unwrap_or_default();
        return Err(Box::new(type_report(status,"",&message(status,&reason),None)))
    }
    let declarations=declarations.unwrap().unwrap();
    let widget=declarations.widget_sources.as_ref();
    let plan=if k::web_data_type_plan(widget.is_some()).unwrap()==1 {widget.unwrap()}else{plan};
    let names=selected_names(plan);
    assert_eq!(job.operation(),3);
    let result=check_collected(&tools.unwrap(),inputs,&declarations.text,&names);
    if job.complete(result.is_ok())==10 {return Ok(None)}
    let error=result.err().unwrap();
    let mut range=None;
    if let Some(at)=error.location {
        let path=at.file.to_string_lossy();
        let mut file=vec![0;path.len()];
        let n=k::web_data_file(path.as_bytes(),&mut file).unwrap();
        assert_eq!(n,file.len() as i64);
        let name=String::from_utf8(file).unwrap();
        if let Some(bytes)=inputs.get(&name) {
            let mut loc=[0;3];
            if k::web_data_location(bytes,at.line,at.col,&mut loc).unwrap()==0 {
                range=Some(Range{file:name,start:loc[0] as usize,end:loc[0] as usize,
                    line:loc[1] as usize,column:loc[2] as usize});
            }
        }
    }
    Err(Box::new(type_report(4,error.code,&message(4,&error.message),range)))
}
